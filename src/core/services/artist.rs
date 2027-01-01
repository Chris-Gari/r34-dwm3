use crate::core::models::artist::{Artist, NewArtist};
use crate::core::schema::artists;
use color_eyre::Result;
use diesel::prelude::*;

pub struct ArtistService<'a> {
    conn: &'a mut SqliteConnection,
}

impl<'a> ArtistService<'a> {
    pub fn new(conn: &'a mut SqliteConnection) -> Self {
        ArtistService { conn }
    }

    pub fn create_artist(&mut self, name: &str, stash_id: i32) -> Result<Artist> {
        let new_artist = NewArtist { name: name.to_string(), stash_id };
        let ret = diesel::insert_into(artists::table)
            .values(new_artist)
            .returning(Artist::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }

    pub fn artist_exists(&mut self, name: &str) -> Result<bool> {
        let ret = diesel::select(diesel::dsl::exists(
            artists::table.filter(artists::name.eq(name)),
        ))
        .get_result(self.conn)?;
        Ok(ret)
    }
}
