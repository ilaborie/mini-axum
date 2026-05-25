use std::convert::Infallible;
use std::fmt::Debug;

use http::Method;
use http::request::Parts;

use crate::prelude::*;

pub trait FromRequest: Sized {
    type Rejection: Debug;

    fn from_request(req: Req) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

pub trait FromParts: Sized {
    type Rejection: Debug;

    fn from_parts(parts: &mut Parts) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

impl FromParts for Method {
    type Rejection = Infallible;

    async fn from_parts(parts: &mut Parts) -> Result<Self, Self::Rejection> {
        let result = parts.method.clone();
        Ok(result)
    }
}

impl<E> FromRequest for E
where
    E: FromParts,
{
    type Rejection = E::Rejection;

    async fn from_request(req: Req) -> Result<Self, Self::Rejection> {
        let (mut parts, _body) = req.into_parts();
        Self::from_parts(&mut parts).await
    }
}

// TODO 4. Specialization for state extractor
