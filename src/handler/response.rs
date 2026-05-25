use std::convert::Infallible;

use crate::prelude::*;

use crate::Resp;

pub trait IntoResponse {
    fn into_response(self) -> Resp;
}

impl IntoResponse for &'static str {
    fn into_response(self) -> Resp {
        Resp::new(self)
    }
}

impl IntoResponse for String {
    fn into_response(self) -> Resp {
        Resp::new(self)
    }
}

impl IntoResponse for Infallible {
    fn into_response(self) -> Resp {
        unreachable!()
    }
}

impl<T, E> IntoResponse for Result<T, E>
where
    T: IntoResponse,
    E: IntoResponse,
{
    fn into_response(self) -> Resp {
        self.map_or_else(E::into_response, T::into_response)
    }
}
