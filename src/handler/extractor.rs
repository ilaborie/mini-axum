use std::convert::Infallible;
use std::fmt::Debug;

use http::Method;

use crate::prelude::*;

pub trait FromRequest: Sized {
    type Rejection: Debug;

    fn from_request(req: Req) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

impl FromRequest for Method {
    type Rejection = Infallible;

    async fn from_request(req: Req) -> Result<Self, Self::Rejection> {
        let result = req.method().clone();
        Ok(result)
    }
}

// TODO 2. Create multiple extractor

// TODO 4. Specialization for state extractor
