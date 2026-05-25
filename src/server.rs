use std::convert::Infallible;
use std::sync::Arc;

use bytes::Bytes;
use http::{Method, StatusCode};
use http_body_util::{BodyExt, Collected, Full};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use owo_colors::OwoColorize;
use tokio::net::TcpStream;

use crate::prelude::*;

/// The routing table shared across every connection, with state already bound.
type Routes = Arc<matchit::Router<BoxedHandler<()>>>;

/// Handles an accepted TCP connection: negotiates HTTP/1.1 or HTTP/2 and serves requests.
///
/// # Error handling
///
/// Connection errors (dropped TCP, invalid HTTP parsing, etc.) are logged to
/// `stderr` and then the connection is abandoned. A real crate would go
/// through `tracing` to get usable spans/levels.
pub(super) async fn accept(io: TokioIo<TcpStream>, routes: Routes) {
    let service =
        service_fn(move |req: http::Request<Incoming>| dispatch(req, Arc::clone(&routes)));
    let res = Builder::new(TokioExecutor::new())
        .serve_connection(io, service)
        .await;
    if let Err(err) = res {
        #[allow(clippy::print_stderr)]
        {
            eprintln!("⚠️ {}", err.yellow());
        }
    }
}

/// Resolves the handler matching the request path and invokes it.
async fn dispatch(
    req: http::Request<Incoming>,
    routes: Routes,
) -> Result<http::Response<Full<Bytes>>, Infallible> {
    let (mut parts, body) = req.into_parts();

    // Get the route handler
    let path = parts.uri.path().to_owned();
    log_request(&parts.method, &path);
    let Ok(route) = routes.at(&path) else {
        log_response(StatusCode::NOT_FOUND);
        return Ok(NOT_FOUND.clone().into_inner());
    };

    // Capture the path parameters
    let params = route.params.iter().collect::<PathParams>();
    parts.extensions.insert(params);

    // Build request
    let bytes = body.collect().await.map_or_default(Collected::to_bytes);
    let req = Req::from(http::Request::from_parts(parts, Full::new(bytes)));

    // Call Handler (state is already bound into the handler by `with_state`)
    let handler = Arc::clone(route.value);
    let resp = handler(req, ()).await;

    log_response(resp.status());
    Ok(resp.into_inner())
}

fn log_request(method: &Method, path: &str) {
    println!(
        "--> {:<6} {}",
        method.to_string().bright_magenta(),
        path.blue()
    );
}

fn log_response(status: StatusCode) {
    let code = status.as_u16();
    if status.is_success() {
        println!("<-- {:<6}", code.bright_green());
    } else {
        println!("<-- {:<6}", code.bright_red());
    }
}
