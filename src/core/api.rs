use booru_rs::rule34::Client;
use color_eyre::Result;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;

use crate::core::config::Config;
use crate::core::models::artist::Artist;
use crate::core::services::ArtistService;

use rustashapi::{
    StashInterface,
    types::{Performer, PerformerCreateInput},
};

pub struct Backend {
    client: Client,
    db: SqliteConnection,
    stash: StashInterface,
}

impl Backend {
    pub async fn new(config: &Config) -> Result<Self> {
        let client = Client::builder()
            .set_credentials(&config.r34_api_key, config.r34_user.to_string())
            .build()?;
        let db = SqliteConnection::establish(&config.database_url)?;
        let stash = StashInterface::builder()
            .api_key(&config.stash_api_key)
            .connect()
            .await?;

        Ok(Backend { client, db, stash })
    }

    pub async fn add_artist(&mut self, name: String) -> Result<Artist> {
        let artist_service = ArtistService::new(&mut self.db);
        let artist: Artist = artist_service.create_artist(&name)?;
        let _: Performer = self
            .stash
            .find_or_create_performer(
                PerformerCreateInput {
                    name,
                    ..Default::default()
                },
                Some("id"),
            )
            .await?;
        Ok(artist)
    }
}
