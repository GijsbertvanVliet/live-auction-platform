mod config;

use axum::extract::{Json, Path, Query};
use axum::{Router, routing::get, routing::post};
use config::get_config;
use tracing::{info, instrument};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().init();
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

#[instrument]
#[axum::debug_handler]
async fn health() -> &'static str {
    info!("keep alive endpoint invoked");
    "KeepAlive Ok"
}

#[derive(serde::Deserialize, Debug)]
struct HelloRequest {
    name: String,
}

#[derive(serde::Serialize)]
struct HelloResponse {
    message: String,
}

#[instrument]
#[axum::debug_handler]
async fn name_from_query(Query(params): Query<HelloRequest>) -> Json<HelloResponse> {
    info!(name = %params.name, "query endpoint invoked");
    create_hello_message(&params.name)
}

#[instrument]
#[axum::debug_handler]
async fn name_from_post_body(Json(payload): Json<HelloRequest>) -> Json<HelloResponse> {
    info!(name = %payload.name, "post endpoint invoked");
    create_hello_message(&payload.name)
}

#[instrument]
#[axum::debug_handler]
async fn name_from_path(Path(value): Path<String>) -> Json<HelloResponse> {
    info!(name = %value, "path endpoint invoked");
    create_hello_message(&value)
}

fn create_hello_message(name: &str) -> Json<HelloResponse> {
    Json(HelloResponse { message: format!("Hello {}!", name) })
}
