use std::marker::Sync;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::prelude::*;

/// Marker wrapper for carrying a JSON-serializable value.
#[derive(Debug, Clone)]
pub struct Json<T>(pub T);

impl<T, S> FromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Sync,
{
    type Rejection = BoxedError;

    async fn from_request(_state: &S, req: Req) -> Result<Self, Self::Rejection> {
        let body = req.into_raw_body().await?;
        let json = serde_json::from_slice(&body)?;
        Ok(Json(json))
    }
}

impl<T> IntoResponse for Json<T>
where
    T: Serialize,
{
    fn into_response(self) -> Resp {
        let mut result = match serde_json::to_string(&self.0) {
            Ok(json) => json.into_response(),
            Err(err) => {
                return Resp::from_rejection(err);
            }
        };
        result.set_content_type(APPLICATION_JSON);

        result
    }
}
