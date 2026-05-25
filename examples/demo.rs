#![allow(
    dead_code,
    unused_imports,
    clippy::unused_async,
    reason = "ease livecode"
)]
use http::Method;
use mini_axum::prelude::*;

mod stage;
pub use stage::*;

#[tokio::main]
async fn main() -> Result<(), BoxedError> {
    let router = Router::new()
        .route("/", hello) // TODO 0. Hello World, no extractor
        // TODO 1. Method extractor
        // .route("/mood", get_mood)
        // TODO 1. JSON extractor
        // .route("/hat", fill_the_hat)
        // TODO 2. multiple extractors
        // .route("/hats/{id}", fill_one_hat)
        // TODO 3. Response
        // TODO 4. State extractor
        // .route("/hats/{id}/rabbit", pull_rabbit)
        .with_state(Stage::new());

    mini_axum::serve("localhost:3000", router).await?;

    Ok(())
}

// --------
// Handlers
// --------

async fn hello() -> Resp {
    Resp::new("Hello World!")
}

// TODO 1
async fn get_mood(verb: Method) -> Resp {
    let mood = AudienceMood::from(verb);
    Resp::new(format!("Mood: {mood}"))
}

// TODO 1
async fn fill_the_hat(Json(payload): Json<serde_json::Value>) -> Resp {
    let hat = Hat::fill(payload);
    Resp::new(format!("{hat:#?}"))
}

// TODO 2
async fn fill_one_hat(Path(id): Path<usize>, Json(payload): Json<serde_json::Value>) -> Resp {
    let hat = HatRack::fill(id, payload);
    Resp::new(format!("{hat:#?}"))
}

// TODO 4
// async fn pull_rabbit(State(state): State<Stage>, Path(id): Path<usize>) -> impl IntoResponse {
//     state.rabbit_pool.pull(id).map(Json)
// }
