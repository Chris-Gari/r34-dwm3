use booru_rs::rule34::Client;
use color_eyre::Result;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;

use crate::core::config::Config;
pub struct Backend {
    client: Client,
    db: SqliteConnection,
}

impl Backend {
    pub fn new(config: &Config) -> Result<Self> {
        let client = Client::builder()
            .set_credentials(&config.r34_api_key, config.r34_user.to_string())
            .build()?;
        let db = SqliteConnection::establish(&config.database_url)?;

        Ok(Backend { client, db })
    }
}
