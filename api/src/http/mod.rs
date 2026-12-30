mod keep_alive;
mod hello;

use axum::Router;
use axum::routing::{get, post};
use keep_alive::health;
use hello::{name_from_query, name_from_post_body, name_from_path};

pub fn router() -> Router {
    Router::new()
        .route("/keep-alive", get(health))
        .route("/hello/from/query", get(name_from_query))
        .route("/hello/from/body", post(name_from_post_body))
        .route("/hello/from/path/{name}", get(name_from_path))
}