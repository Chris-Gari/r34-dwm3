use crate::core::models::artist::{Artist, NewArtist};
use crate::core::schema::artists;
use color_eyre::Result;
use diesel::prelude::*;

pub struct ArtistService<'a> {
    conn: &'a mut SqliteConnection,
}

impl ArtistService<'_> {
    pub fn new<'a>(conn: &'a mut SqliteConnection) -> ArtistService {
        ArtistService { conn }
    }

    pub fn create_artist(&mut self, name: &str) -> Result<Artist> {
        let new_artist = NewArtist { name };
        let ret = diesel::insert_into(artists::table)
            .values(new_artist)
            .returning(Artist::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }
}
