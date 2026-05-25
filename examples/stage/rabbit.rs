use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use http::StatusCode;
use mini_axum::prelude::*;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Rabbit(&'static str);

#[derive(Debug, Clone, derive_more::Error, derive_more::Display)]
pub enum RabbitError {
    #[display("No more rabbit")]
    MissingRabbit,

    #[display("Too many rabbits")]
    FactorialOverflow,
}

// TODO 3
// impl IntoResponse for RabbitError {
//     fn into_response(self) -> Resp {
//         let mut result = Resp::from_rejection(self);
//         result.set_status_code(StatusCode::NOT_FOUND);
//         result
//     }
// }

// Rabbit Pool
#[derive(Debug, Clone)]
pub struct RabbitPool(Arc<AtomicUsize>);

impl RabbitPool {
    pub fn pull(&self, id: usize) -> Result<Rabbit, RabbitError> {
        let result = self
            .0
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |value| {
                if value == 0 { None } else { Some(value - 1) }
            });

        if result.is_ok() {
            println!("\t\t\t#{id} 🪄 Hop!");
            Ok(Rabbit("🐰"))
        } else {
            println!("\t\t\t#{id} 😅 Oops!");
            Err(RabbitError::MissingRabbit)
        }
    }
}

impl Default for RabbitPool {
    fn default() -> Self {
        let inner = Arc::new(AtomicUsize::new(2));
        Self(inner)
    }
}
