use axum::{Router, routing::get};
use common::BIDS_TOPIC;

#[tokio::main]
async fn main() {
    println!("Bids topic is {}.", BIDS_TOPIC);

    let app = Router::new().route("/keepAlive", get( health ));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[axum::debug_handler]
async fn health() -> &'static str {
    "KeepAlive Ok"
}
