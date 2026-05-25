#![allow(unused_imports, unreachable_pub, reason = "ease livecode")]

use crate::prelude::*;

mod extractor;
pub use extractor::*;

mod response;
pub use response::*;

/// The route handler should implement that
pub trait Handler<T, S>: Clone + Send + Sync + 'static {
    async fn call(self, req: Req, state: S) -> Resp;
}

// TODO 0 Blanket implementation for function without parameters
// impl<F, S, Fut> Handler<(), S> for F
// where
//     F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
//     Fut: Future<Output = Resp> + Send,
//     S: Send + Clone,
// {
//     async fn call(self, _req: Req, _state: S) -> Resp {
//         self().await
//     }
// }

// TODO 1 impl with one parameter

// TODO 2 impl with many parameters
// #[allow(non_snake_case, unused_mut)]
