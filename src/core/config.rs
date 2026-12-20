use color_eyre::Result;
use color_eyre::eyre::{Context, eyre};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
extern crate dirs;

#[derive(Debug)]
pub struct Config {
    pub r34_api_key: String,
    pub r34_user: String,
    pub database_url: String,
}

impl Config {
    pub fn new() -> Result<Config> {
        let config_path = config_path()?;
        let config = read_config(config_path)?;
        Ok(config)
    }
}

fn read_config(path: PathBuf) -> Result<Config> {
    let content = fs::read_to_string(&path)?;
    let json: HashMap<String, String> = serde_json::from_str(&content).wrap_err(format!(
        "Config values must be JSON strings. Config was found at {}.",
        &path.display()
    ))?;
    let config = parse_config(json)?;
    Ok(config)
}

fn parse_config(json: HashMap<String, String>) -> Result<Config> {
    let api_key = json.get("API_KEY").ok_or_else(|| eyre!("no API_KEY set"))?;
    let user_id = json.get("USER_ID").ok_or_else(|| eyre!("no USER_ID set"))?;
    let database_url = json
        .get("DATABASE_URL")
        .ok_or_else(|| eyre!("no DATABASE_URL set"))?;
    Ok(Config {
        r34_api_key: String::from(api_key),
        r34_user: String::from(user_id),
        database_url: String::from(database_url),
    })
}

fn config_path() -> Result<std::path::PathBuf> {
    let mut config_dir = dirs::config_dir().ok_or_else(|| eyre!("no config dir"))?;
    config_dir.push("r34_dwm2");
    config_dir.push("config.json");
    Ok(config_dir)
}
