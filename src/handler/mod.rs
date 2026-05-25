#![allow(unused_imports, unreachable_pub, reason = "ease livecode")]
use std::fmt::Debug;
use std::future::Future;
use std::marker::Send;

use crate::prelude::*;

mod extractor;
pub use extractor::*;

mod response;
pub use response::*;

/// The route handler should implement that
pub trait Handler<T, S>: Clone + Send + Sync + 'static {
    fn call(self, req: Req, state: S) -> impl Future<Output = Resp> + Send;
}

// Blanket implementation for function without parameters
impl<F, S, Fut, R> Handler<(), S> for F
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = R> + Send,
    R: IntoResponse,
    S: Send + Clone,
{
    async fn call(self, _req: Req, _state: S) -> Resp {
        let result = self().await;
        result.into_response()
    }
}

macro_rules! impl_handler {
    ($($t:ident),* ) => {
         #[allow(non_snake_case, unused_mut)]
         impl<F, $($t,)* Last, S, Fut, R, M> Handler<($($t,)* Last, M), S> for F
        where
            F: FnOnce($($t,)* Last) -> Fut + Clone + Send + Sync + 'static,
            $(
                $t: FromParts<S> + Send,
            )*
            Last: FromRequest<S, M> + Send,
            Fut: Future<Output = R> + Send,
            R: IntoResponse,
            S: Send + Clone,
        {
            async fn call(self, req: Req, state: S) -> Resp {
                let (mut parts, body) = req.into_parts();

                $(
                    let $t = match $t::from_parts(&state, &mut parts).await {
                        Ok(value) => value,
                        Err(err) => return err.into_response(),
                    };
                )*

                let req = Req::from_parts(parts, body);
                let last = match Last::from_request(&state, req).await {
                    Ok(value) => value,
                    Err(err) => return err.into_response(),
                };

                let result = self($($t,)* last).await;
                result.into_response()
            }
        }
    };
}

impl_handler!();
impl_handler!(T);
impl_handler!(T1, T2);
impl_handler!(T1, T2, T3);
// ...
