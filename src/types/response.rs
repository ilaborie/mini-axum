use std::fmt::Debug;
use std::sync::LazyLock;

use bytes::Bytes;
use http::header::CONTENT_TYPE;
use http::{HeaderValue, StatusCode};
use http_body_util::Full;

pub(crate) const APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");

pub(crate) static NOT_FOUND: LazyLock<Resp> = LazyLock::new(|| {
    let mut result = Resp::new(Bytes::from_static(b"Not Found"));
    result.set_status_code(StatusCode::NOT_FOUND);
    result
});

/// Outgoing HTTP response, body materialized.
#[derive(Debug, Clone, derive_more::Deref)]
pub struct Resp(http::Response<Full<Bytes>>);

impl Resp {
    /// Builds a 200 OK [`Resp`] from a payload.
    pub fn new(payload: impl Into<Bytes>) -> Resp {
        let inner = http::Response::new(Full::new(payload.into()));
        Self(inner)
    }

    /// Builds a 500 Internal Server Error response from an error.
    pub fn from_rejection(rejection: impl Debug) -> Self {
        let message = format!("Rejection {rejection:#?}");
        let mut result = Self::new(message);
        result.set_status_code(StatusCode::INTERNAL_SERVER_ERROR);
        result
    }

    pub fn set_status_code(&mut self, status: StatusCode) {
        *self.0.status_mut() = status;
    }

    pub fn set_content_type(&mut self, content_type: HeaderValue) {
        self.0.headers_mut().insert(CONTENT_TYPE, content_type);
    }

    pub(crate) fn into_inner(self) -> http::Response<Full<Bytes>> {
        self.0
    }
}
