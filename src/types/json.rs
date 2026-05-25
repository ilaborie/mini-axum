use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::prelude::*;

/// Marker wrapper for carrying a JSON-serializable value.
#[derive(Debug, Clone)]
pub struct Json<T>(pub T);

// TODO 1 impl FromRequest
// impl<T> FromRequest for Json<T>
// where
//     T: DeserializeOwned,
// {
//     type Rejection = BoxedError;

//     async fn from_request(req: Req) -> Result<Self, Self::Rejection> {
//         let body = req.into_raw_body().await?;
//         let t = serde_json::from_slice(&body)?;
//         Ok(Json(t))
//     }
// }

// TODO 3 impl IntoResponse
// impl<T> IntoResponse for Json<T>
// where
//     T: Serialize,
// {
//     fn into_response(self) -> Resp {
//         let json = match serde_json::to_string(&self.0) {
//             Ok(s) => s,
//             Err(error) => return Resp::from_rejection(error),
//         };

//         let mut result = Resp::new(json);
//         result.set_content_type(APPLICATION_JSON);
//         result
//     }
// }
