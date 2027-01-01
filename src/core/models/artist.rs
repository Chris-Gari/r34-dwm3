use crate::core::schema::artists;
use diesel::prelude::*;

#[derive(HasQuery)]
#[diesel(table_name = artists)]
pub struct Artist {
    pub id: i32,
    pub name: String,
    pub stash_id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = artists)]
pub struct NewArtist<'a> {
    pub name: &'a str,
    pub stash_id: i32,
}
