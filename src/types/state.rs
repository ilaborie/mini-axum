use std::convert::Infallible;

use http::request::Parts;

use crate::prelude::*;

/// Marker wrapper exposing the application state `T` to a handler.
pub struct State<T>(pub T);

// TODO 4
// impl<S> FromParts<S> for State<S>
// where
//     S: Send + Sync + Clone,
// {
//     type Rejection = Infallible;

//     async fn from_parts(state: &S, _req: &mut Parts) -> Result<Self, Self::Rejection> {
//         Ok(Self(state.clone()))
//     }
// }
