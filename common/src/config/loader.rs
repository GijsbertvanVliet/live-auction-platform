use config::{Config, ConfigError, Environment, File, Map};
use serde::de::DeserializeOwned;

pub fn load<T: DeserializeOwned>(path: &str) -> Result<T, ConfigError> {
    load_with_vars(path, None)
}

fn load_with_vars<T: DeserializeOwned>(
    path: &str,
    custom_environment: Option<Map<String, String>>,
) -> Result<T, ConfigError> {
    Config::builder()
        .add_source(File::with_name(path))
        .add_source(
            Environment::with_prefix("APP")
                .prefix_separator("__")
                .separator("__")
                .source(custom_environment),
        )
        .build()?
        .try_deserialize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct ApplicationConfig {
        api: ApiConfig,
    }

    #[derive(Debug, Deserialize, PartialEq)]
    struct ApiConfig {
        port: u16,
    }

    #[test]
    fn get_config_from_file() -> Result<(), ConfigError> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/test-resources/test_config.toml");
        let config = load_with_vars::<ApplicationConfig>(path, Some(Map::new()))?;
        let expected = ApplicationConfig { api: ApiConfig { port: 8080 } };
        assert_eq!(config, expected);
        Ok(())
    }

    #[test]
    fn get_config_from_file_with_environment_override() -> Result<(), ConfigError> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/test-resources/test_config.toml");
        let mut vars = Map::new();
        vars.insert("APP__API__PORT".to_string(), 9090.to_string());
        let config = load_with_vars::<ApplicationConfig>(path, Some(vars))?;
        let expected = ApplicationConfig { api: ApiConfig { port: 9090 } };
        assert_eq!(config, expected);
        Ok(())
    }
}
