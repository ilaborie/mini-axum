#![allow(unused_imports, unreachable_pub, reason = "ease livecode")]
use std::fmt::Debug;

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
impl<F, S, Fut> Handler<(), S> for F
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Resp> + Send,
    S: Send + Clone,
{
    async fn call(self, _req: Req, _state: S) -> Resp {
        self().await
    }
}

// 1 impl with one parameter
impl<F, T, S, Fut> Handler<T, S> for F
where
    F: FnOnce(T) -> Fut + Clone + Send + Sync + 'static,
    T: FromRequest,
    Fut: Future<Output = Resp> + Send,
    S: Send + Clone,
{
    async fn call(self, req: Req, _state: S) -> Resp {
        let t = match T::from_request(req).await {
            Ok(value) => value,
            Err(err) => return Resp::from_rejection(err),
        };
        self(t).await
    }
}

// TODO 2 impl with many parameters
// #[allow(non_snake_case, unused_mut)]
