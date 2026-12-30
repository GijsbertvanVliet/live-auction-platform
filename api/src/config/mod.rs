use common::config::load;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct ApiConfig {
    pub port: u16,
}

pub fn get_config() -> anyhow::Result<ApiConfig> {
    /*
     * when running the api in a container the `CARGO_MANIFEST_DIR` is not available.
     * So the path to the application_config.toml file should be given in the CONFIG_PATH environment variable instead.
     */
    let path = std::env::var("CONFIG_PATH").unwrap_or_else(|_| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/resources/application_config.toml").to_string()
    });
    Ok(load::<ApiConfig>(&path)?)
}
