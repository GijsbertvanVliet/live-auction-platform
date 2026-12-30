use common::config::load;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
pub struct ApiConfig {
    pub port: u16,
}

pub fn get_config() -> anyhow::Result<ApiConfig> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/resources/application_config.toml");
    Ok(load::<ApiConfig>(path)?)
}
