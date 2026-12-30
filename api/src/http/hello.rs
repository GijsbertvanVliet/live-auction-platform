use axum::Json;
use axum::extract::{Path, Query};
use tracing::{info, instrument};

#[derive(serde::Deserialize, Debug)]
pub(super) struct HelloRequest {
    name: String,
}

#[derive(serde::Serialize)]
pub(super) struct HelloResponse {
    message: String,
}

#[instrument]
#[axum::debug_handler]
pub(super) async fn name_from_query(Query(params): Query<HelloRequest>) -> Json<HelloResponse> {
    info!(name = %params.name, "query endpoint invoked");
    create_hello_message(&params.name)
}

#[instrument]
#[axum::debug_handler]
pub(super) async fn name_from_post_body(Json(payload): Json<HelloRequest>) -> Json<HelloResponse> {
    info!(name = %payload.name, "post endpoint invoked");
    create_hello_message(&payload.name)
}

#[instrument]
#[axum::debug_handler]
pub(super) async fn name_from_path(Path(value): Path<String>) -> Json<HelloResponse> {
    info!(name = %value, "path endpoint invoked");
    create_hello_message(&value)
}

fn create_hello_message(name: &str) -> Json<HelloResponse> {
    Json(HelloResponse { message: format!("Hello {}!", name) })
}
