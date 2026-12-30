mod config;

use axum::extract::{Json, Path, Query};
use axum::{Router, routing::get, routing::post};
use config::get_config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let api_config = get_config()?;
    let app = Router::new()
        .route("/keep-alive", get(health))
        .route("/hello/from/query", get(name_from_query))
        .route("/hello/from/body", post(name_from_post_body))
        .route("/hello/from/path/{name}", get(name_from_path));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", api_config.port)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[axum::debug_handler]
async fn health() -> &'static str {
    "KeepAlive Ok"
}

#[derive(serde::Deserialize)]
struct HelloRequest {
    name: String,
}

#[derive(serde::Serialize)]
struct HelloResponse {
    message: String,
}

#[axum::debug_handler]
async fn name_from_query(Query(params): Query<HelloRequest>) -> Json<HelloResponse> {
    create_hello_message(&params.name)
}

#[axum::debug_handler]
async fn name_from_post_body(Json(payload): Json<HelloRequest>) -> Json<HelloResponse> {
    create_hello_message(&payload.name)
}

#[axum::debug_handler]
async fn name_from_path(Path(value): Path<String>) -> Json<HelloResponse> {
    create_hello_message(&value)
}

fn create_hello_message(name: &str) -> Json<HelloResponse> {
    Json(HelloResponse { message: format!("Hello {}!", name) })
}
