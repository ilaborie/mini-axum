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

macro_rules! impl_handler {
    ($($t:ident),* ) => {
        #[allow(non_snake_case, unused_mut )]
        impl<F, $($t,)* Last, S, Fut> Handler<($($t,)* Last,), S> for F
        where
            F: FnOnce($($t,)* Last) -> Fut + Clone + Send + Sync + 'static,
            $(
                $t: FromParts + Send,
            )*
            Last: FromRequest + Send,
            Fut: Future<Output = Resp> + Send,
            S: Send + Clone,
        {
            async fn call(self, req: Req, _state: S) -> Resp {
                let (mut parts, body) = req.into_parts();

                $(
                    let $t = match $t::from_parts(&mut parts).await {
                        Ok(value) => value,
                        Err(err) => return Resp::from_rejection(err),
                    };
                )*

                let req = Req::from_parts(parts, body);
                let last = match Last::from_request(req).await {
                    Ok(value) => value,
                    Err(err) => return Resp::from_rejection(err),
                };

                self($($t,)* last).await
            }
        }
    };
}

impl_handler!();
impl_handler!(T);
impl_handler!(T1, T2);
impl_handler!(T1, T2, T3);
// ...
