mod config;
mod http;

use config::get_config;
use http::router;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().init();
    let api_config = get_config()?;
    let app = router();

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", api_config.port)).await?;
    tracing::info!(port = api_config.port, "api listening");
    axum::serve(listener, app).await?;
    Ok(())
}
