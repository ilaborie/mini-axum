use std::pin::Pin;
use std::sync::Arc;

use crate::prelude::*;

pub(crate) type BoxedFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

pub(crate) type BoxedHandler<S> = Arc<dyn Fn(Req, S) -> BoxedFuture<Resp> + Send + Sync + 'static>;

/// A router mapping URL paths to handlers.
///
/// The type parameter `S` is the application state the router still *requires*.
/// Handlers are registered while `S` is unbound; calling [`Router::with_state`]
/// supplies the value and yields a `Router<()>`. Only a `Router<()>` can be
/// passed to [`serve`](crate::serve) — a router still missing its state will not
/// compile, mirroring axum's type-state builder.
pub struct Router<S = ()> {
    routes: Vec<(String, BoxedHandler<S>)>,
}

impl<S> Default for Router<S> {
    fn default() -> Self {
        Self { routes: Vec::new() }
    }
}

impl<S> Router<S> {
    /// Creates an empty router.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a handler for a given path.
    ///
    /// The route is only validated against `matchit` when the server starts
    /// (see [`serve`](crate::serve)), since the routing table is built then.
    #[must_use]
    pub fn route<T, H>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        S: Send + 'static,
    {
        let boxed: BoxedHandler<S> = Arc::new(move |req, state| {
            let handler = handler.clone();
            Box::pin(async move { handler.call(req, state).await })
        });
        self.routes.push((path.to_owned(), boxed));
        self
    }
}

impl<S> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    /// Supplies the application state, binding it into every handler.
    ///
    /// The resulting `Router<()>` no longer carries an outstanding state
    /// requirement and can be served.
    ///
    /// Unlike axum's `with_state<S2>(self, state: S) -> Router<S2>` (whose free
    /// outer state enables nested routers), this mini-lib has no nesting and
    /// always returns `Router<()>`.
    #[must_use]
    pub fn with_state(self, state: S) -> Router<()> {
        let routes = self
            .routes
            .into_iter()
            .map(|(path, inner)| {
                let state = state.clone();
                let wrapped: BoxedHandler<()> = Arc::new(move |req, ()| inner(req, state.clone()));
                (path, wrapped)
            })
            .collect();
        Router { routes }
    }
}

impl Router<()> {
    /// Consumes the router, yielding its registered `(path, handler)` pairs.
    ///
    /// Used by [`serve`](crate::serve) to build the `matchit` routing table.
    pub(crate) fn into_routes(self) -> Vec<(String, BoxedHandler<()>)> {
        self.routes
    }
}
