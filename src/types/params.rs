use std::str::FromStr;

use crate::prelude::*;

/// Route parameters captured by `matchit` (e.g. `/users/{id}` → `id=42`).
#[derive(Debug, Clone, Default, derive_more::Deref)]
pub(crate) struct PathParams(Vec<(String, String)>);

impl<'k, 'v> FromIterator<(&'k str, &'v str)> for PathParams {
    fn from_iter<I: IntoIterator<Item = (&'k str, &'v str)>>(iter: I) -> Self {
        let params = iter
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        Self(params)
    }
}

/// Extractor for a single route parameter, parsed via [`FromStr`].
#[derive(Debug, Clone)]
pub struct Path<T>(pub T);

// TODO 1
// impl<T> FromRequest for Path<T>
// where
//     T: FromStr,
//     <T as FromStr>::Err: std::error::Error + 'static,
// {
//     type Rejection = PathExtractionError;

//     async fn from_request(req: Req) -> Result<Self, Self::Rejection> {
//         let (parts, _) = req.into_parts();
//         let params = parts
//             .extensions
//             .get::<PathParams>()
//             .ok_or(PathExtractionError::NoExtraction)?;

//         let (_key, value) = params
//             .first()
//             .ok_or(PathExtractionError::MissingParam { index: 0 })?;

//         let result =
//             T::from_str(value).map_err(|err| PathExtractionError::FromStr(Box::new(err)))?;

//         Ok(Self(result))
//     }
// }

#[derive(Debug, derive_more::Error, derive_more::Display)]
pub enum PathExtractionError {
    #[display("No parameter extracted")]
    NoExtraction,

    #[display("Missing parameter at index {index}")]
    MissingParam {
        index: usize,
    },

    FromStr(Box<dyn std::error::Error>),
}

// TODO 3
// impl IntoResponse for PathExtractionError {
//     fn into_response(self) -> Resp {
//         let mut result = Resp::from_rejection(self);
//         result.set_status_code(StatusCode::BAD_REQUEST);
//         result
//     }
// }

// LATER implementation for tuples (T1, ..., Tn) with a macro_rules
// LATER URL string decoding with percent_encoding
// 💡: we could add a further extractor that dynamically deserializes a struct T by simulating a map<attribute, value | value[]>
