use crate::core::schema::{artists, posts, schedule};
use diesel::prelude::*;

#[derive(Insertable)]
#[diesel(table_name = posts)]
pub struct Post<'a> {
    pub id: i32,
    pub hash: &'a str,
    pub path: &'a str,
    pub downloaded: bool,
}

#[derive(Insertable)]
#[diesel(table_name = artists)]
pub struct Artist<'a> {
    pub id: i32,
    pub name: &'a str,
}

#[derive(Insertable)]
#[diesel(table_name = schedule)]
pub struct Schedule {
    pub id: i32,
    pub count: i32,
    pub artist_id: i32,
}
