use crate::prelude::*;

/// Generic error type for the crate.
#[derive(Debug, derive_more::Display)]
pub struct BoxedError(Box<dyn std::error::Error + Send + Sync>);

impl<E> From<E> for BoxedError
where
    E: std::error::Error + Send + Sync + 'static,
{
    fn from(value: E) -> Self {
        Self(Box::new(value))
    }
}

// TODO 3
// impl IntoResponse for BoxedError {
//     fn into_response(self) -> Resp {
//         Resp::from_rejection(self)
//     }
// }
