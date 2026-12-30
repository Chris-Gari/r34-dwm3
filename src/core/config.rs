use color_eyre::Result;
use color_eyre::eyre::{Context, eyre};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
extern crate dirs;

#[derive(Clone, Copy)]
enum ConfigKey {
    Rule34ApiKey,
    Rule34UserId,
    DatabaseUrl,
    StashApiKey,
}

impl ConfigKey {
    fn as_str(self) -> &'static str {
        match self {
            ConfigKey::Rule34ApiKey => "RULE34_API_KEY",
            ConfigKey::Rule34UserId => "RULE34_USER_ID",
            ConfigKey::DatabaseUrl => "R34DWM_DATABASE_URL",
            ConfigKey::StashApiKey => "STASH_API_KEY",
        }
    }
}

#[derive(Debug)]
pub struct Config {
    pub r34_api_key: String,
    pub r34_user: u32,
    pub database_url: String,
    pub stash_api_key: String,
}

impl Config {
    pub fn new() -> Result<Config> {
        let config_path = config_path()?;

        if !config_path.exists() {
            create_config(&config_path)?;
        };

        let config = read_config(config_path)?;
        Ok(config)
    }
}

fn read_config(path: PathBuf) -> Result<Config> {
    let content = fs::read_to_string(&path)?;
    let json: Value = serde_json::from_str(&content).wrap_err(format!(
        "Failed to parse config JSON at {}.",
        &path.display()
    ))?;
    let json = json.as_object().ok_or_else(|| {
        eyre!(
            "Config must be a JSON object. Config was found at {}.",
            path.display()
        )
    })?;
    let config = parse_config(json)?;
    Ok(config)
}

fn parse_config(json: &serde_json::Map<String, Value>) -> Result<Config> {
    let r34_api_key = get_string(json, ConfigKey::Rule34ApiKey)?;
    let r34_user = get_u32(json, ConfigKey::Rule34UserId)?;
    let database_url = get_string(json, ConfigKey::DatabaseUrl)?;
    let stash_api_key = get_string(json, ConfigKey::StashApiKey)?;
    Ok(Config {
        r34_api_key,
        r34_user,
        database_url,
        stash_api_key,
    })
}

fn get_string(json: &serde_json::Map<String, Value>, key: ConfigKey) -> Result<String> {
    let name = key.as_str();
    match json.get(name) {
        Some(Value::String(v)) => Ok(v.clone()),
        Some(Value::Number(v)) => Ok(v.to_string()),
        Some(Value::Bool(v)) => Ok(v.to_string()),
        Some(_) => Err(eyre!("{name} must be a string, number, or bool")),
        None => Err(eyre!("no {name} set")),
    }
}

fn get_u32(json: &serde_json::Map<String, Value>, key: ConfigKey) -> Result<u32> {
    let name = key.as_str();
    match json.get(name) {
        Some(Value::Number(v)) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| eyre!("{name} must be a valid u32")),
        Some(Value::String(v)) => v
            .parse::<u32>()
            .wrap_err_with(|| format!("{name} must be a valid u32")),
        Some(_) => Err(eyre!("{name} must be a u32 or string")),
        None => Err(eyre!("no {name} set")),
    }
}

#[cfg(debug_assertions)]
fn config_path() -> Result<PathBuf> {
    let mut path = std::env::current_dir().wrap_err("no current dir")?;
    path.push("r34_dwm/config.json");
    Ok(path)
}

#[cfg(not(debug_assertions))]
fn config_path() -> Result<PathBuf> {
    let mut path = dirs::config_dir().ok_or_else(|| eyre!("no config dir"))?;
    path.push("r34-dwm/config.json");
    Ok(path)
}

fn create_config(path: &std::path::Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).wrap_err_with(|| {
            format!("Failed to create config directory at {}", parent.display())
        })?;
    }

    let mut default = serde_json::Map::new();
    default.insert(
        ConfigKey::Rule34ApiKey.as_str().into(),
        Value::String(String::new()),
    );
    default.insert(ConfigKey::Rule34UserId.as_str().into(), Value::from(0));
    default.insert(
        ConfigKey::DatabaseUrl.as_str().into(),
        Value::from("sqlite:r34.db"),
    );
    default.insert(
        ConfigKey::StashApiKey.as_str().into(),
        Value::String(String::new()),
    );
    let default = Value::Object(default);

    fs::write(
        path,
        serde_json::to_string_pretty(&default).wrap_err("Failed to serialize default config")?,
    )
    .wrap_err_with(|| format!("Failed to create config file at {}", path.display()))?;

    Ok(())
}
