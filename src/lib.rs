//! # mini-axum
//!
//! A minimal reimplementation of [axum](https://github.com/tokio-rs/axum) for
//! educational purposes. The goal is to illustrate the Rust mechanisms that
//! underpin a modern asynchronous web framework:
//!
//! - **Type erasure** via `Box<dyn Future>` and `Arc<dyn Fn>` to store
//!   heterogeneous handlers in a single routing table.
//! - **Choice of bounds** (`Send`, `Sync`, `'static`, `Clone`) imposed by
//!   tokio's multi-threaded execution model.
//! - **Integration with hyper** through the `hyper-util` layer.
//!
//! # Architecture
//!
//! ```text
//! serve ──────► accept (1 tokio task per connection)
//!                 │
//!                 ├─ hyper Builder (negotiates HTTP/1.1 or HTTP/2)
//!                 │
//!                 └─► dispatch (1 call per HTTP request)
//!                       │
//!                       ├─ matchit (path lookup)
//!                       │
//!                       └─► Handler::call (user code)
//! ```
//!
//! # Limitations (intentional)
//!
//! - No support for streaming bodies (everything is aggregated into `Bytes`).
//! - No routing by HTTP method (a single handler per path, all methods combined).
//! - The `Path<T>` extractor is intentionally minimal: it grabs the first
//!   captured parameter via `FromStr`, without matching the name or supporting tuples.
//! - No middleware / [`tower::Layer`](https://docs.rs/tower/latest/tower/trait.Layer.html).
//! - No structured observability (`println!` logs rather than `tracing`).

use std::sync::Arc;

use hyper_util::rt::TokioIo;
use owo_colors::OwoColorize;
use tokio::net::{TcpListener, ToSocketAddrs};

mod handler;

mod server;

mod router;

mod types;

pub mod prelude;
use self::prelude::*;

/// Starts the HTTP server: listens on `addr` and dispatches each connection
/// to `router`.
///
/// Only a fully-stated `Router<()>` can be served: a router still awaiting its
/// state (`Router<S>`) will not type-check here, which is the whole point of the
/// type-state builder.
///
/// # Errors
///
/// Returns an error if binding to `addr` fails (port in use, permission
/// denied, etc.) or if a registered path is not a valid `matchit` route.
/// Once the loop has started, per-connection errors are propagated via `?`
/// and terminate the server
/// — a real framework would log them and carry on.
pub async fn serve(addr: impl ToSocketAddrs, router: Router<()>) -> Result<(), BoxedError> {
    let mut matched = matchit::Router::new();
    for (path, handler) in router.into_routes() {
        matched.insert(path, handler)?;
    }
    let matched = Arc::new(matched);

    let listener = TcpListener::bind(addr).await?;
    if let Ok(addr) = listener.local_addr() {
        println!("mini-axum running on {}", addr.bright_blue());
    }

    loop {
        let (socket, _) = listener.accept().await?;
        let io = TokioIo::new(socket);

        tokio::spawn(server::accept(io, Arc::clone(&matched)));
    }
}
