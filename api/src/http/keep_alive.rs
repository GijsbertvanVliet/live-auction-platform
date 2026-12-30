use tracing::{info, instrument};

#[instrument]
#[axum::debug_handler]
pub(super) async fn health() -> &'static str {
    info!("keep alive endpoint invoked");
    "KeepAlive Ok"
}
