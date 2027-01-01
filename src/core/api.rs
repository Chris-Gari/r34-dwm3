use booru_rs::rule34::Client;
use color_eyre::Result;
use color_eyre::eyre::eyre;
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

    pub async fn add_artist(&mut self, name: &str) -> Result<Artist> {
        let artist_service = &mut ArtistService::new(&mut self.db);

        if artist_service.artist_exists(name)? {
            return Err(eyre!("{name} is already added"));
        }

        let performer: Performer = self
            .stash
            .find_or_create_performer(
                PerformerCreateInput {
                    name: name.to_string(),
                    ..Default::default()
                },
                Some("id"),
            )
            .await?;
        let performer_id = performer
            .id
            .as_ref()
            .and_then(|id| id.as_i64())
            .and_then(|id| i32::try_from(id).ok())
            .ok_or_else(|| eyre!("Stash returned an invalid performer id for {name}"))?;
        let artist: Artist = artist_service.create_artist(name, performer_id)?;
        Ok(artist)
    }

}
