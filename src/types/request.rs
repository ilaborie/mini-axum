use bytes::Bytes;
use http::request::Parts;
use http_body_util::{BodyExt, Full};

use crate::BoxedError;

/// Incoming HTTP request, body materialized.
#[derive(Debug, derive_more::Deref, derive_more::From)]
pub struct Req(http::Request<Full<Bytes>>);

impl Req {
    pub(crate) async fn into_raw_body(self) -> Result<Vec<u8>, BoxedError> {
        let content = self.0.into_body().collect().await?;
        Ok(content.to_bytes().to_vec())
    }

    pub fn from_parts(parts: Parts, body: Full<Bytes>) -> Self {
        Self(http::Request::from_parts(parts, body))
    }

    pub fn into_parts(self) -> (Parts, Full<Bytes>) {
        self.0.into_parts()
    }
}
