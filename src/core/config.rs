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
    StashUrl,
    MediaDrives,
    Rule34ApiUrl,
}

impl ConfigKey {
    fn as_str(self) -> &'static str {
        match self {
            ConfigKey::Rule34ApiKey => "RULE34_API_KEY",
            ConfigKey::Rule34UserId => "RULE34_USER_ID",
            ConfigKey::DatabaseUrl => "R34DWM_DATABASE_URL",
            ConfigKey::StashApiKey => "STASH_API_KEY",
            ConfigKey::StashUrl => "STASH_URL",
            ConfigKey::MediaDrives => "R34DWM_MEDIA_DRIVES",
            ConfigKey::Rule34ApiUrl => "RULE34_API_URL",
        }
    }
}


#[derive(Debug)]
pub struct Config {
    pub r34_api_key: String,
    pub r34_user: u32,
    pub database_url: String,
    pub stash_api_key: String,
    /// Base URL of the Stash server including the port, e.g. `http://localhost:9999` or
    /// `https://stash.example.com` behind a reverse proxy. `/graphql` is optional.
    pub stash_url: String,
    /// Root of each drive used for media, e.g. `/mnt/drive1`. Files go under
    /// `<drive>/r34dwm_media/<artist>/`.
    pub media_drives: Vec<PathBuf>,
    /// Base URL of a Rule34-compatible API (`/index.php` is appended by booru-rs). `None`
    /// uses the official API; set it to point the app at a mirror or a fake server.
    pub r34_api_url: Option<String>,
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
    let stash_url = get_url(json, ConfigKey::StashUrl)?;
    let media_drives = get_path_list(json, ConfigKey::MediaDrives)?;
    let r34_api_url = get_optional_url(json, ConfigKey::Rule34ApiUrl)?;
    Ok(Config {
        r34_api_key,
        r34_user,
        database_url,
        stash_api_key,
        stash_url,
        media_drives,
        r34_api_url,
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

fn get_url(json: &serde_json::Map<String, Value>, key: ConfigKey) -> Result<String> {
    let name = key.as_str();
    let url = get_string(json, key)?.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(eyre!(
            "{name} must be an http:// or https:// URL including the port if needed, e.g. http://localhost:9999"
        ));
    }
    Ok(url)
}


/// Like [`get_url`], but a missing key or an empty string means "not set". A trailing `/` is
/// dropped.
fn get_optional_url(
    json: &serde_json::Map<String, Value>,
    key: ConfigKey,
) -> Result<Option<String>> {
    match json.get(key.as_str()) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => return Ok(None),
        Some(_) => {}
    }
    let url = get_url(json, key)?;
    Ok(Some(url.trim_end_matches('/').to_string()))
}

fn get_path_list(json: &serde_json::Map<String, Value>, key: ConfigKey) -> Result<Vec<PathBuf>> {
    let name = key.as_str();
    let Some(value) = json.get(name) else {
        return Err(eyre!("no {name} set"));
    };
    let items = value
        .as_array()
        .ok_or_else(|| eyre!("{name} must be a list of paths, e.g. [\"/mnt/drive1\"]"))?;
    items
        .iter()
        .map(|item| match item.as_str().map(str::trim) {
            Some(path) if !path.is_empty() => Ok(PathBuf::from(path)),
            _ => Err(eyre!("{name} entries must be non-empty path strings")),
        })
        .collect()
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
