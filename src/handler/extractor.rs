use std::convert::Infallible;

use http::Method;
use http::request::Parts;

use crate::prelude::*;

pub trait FromRequest<S, M = specialization::ViaRequest>: Sized {
    type Rejection: IntoResponse;

    fn from_request(
        state: &S,
        req: Req,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

pub trait FromParts<S>: Sized {
    type Rejection: IntoResponse;

    fn from_parts(
        state: &S,
        parts: &mut Parts,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

impl<S> FromParts<S> for Method
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_parts(_state: &S, parts: &mut Parts) -> Result<Self, Self::Rejection> {
        let result = parts.method.clone();
        Ok(result)
    }
}

impl<E, S> FromRequest<S, specialization::ViaParts> for E
where
    E: FromParts<S>,
    S: Send + Sync,
{
    type Rejection = E::Rejection;

    async fn from_request(state: &S, req: Req) -> Result<Self, Self::Rejection> {
        let (mut parts, _body) = req.into_parts();
        Self::from_parts(state, &mut parts).await
    }
}

// Specialization for state extractor
pub(crate) mod specialization {
    pub enum ViaRequest {}
    pub enum ViaParts {}
}
