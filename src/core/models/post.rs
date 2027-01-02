use crate::core::schema::posts;

use diesel::prelude::*;
#[derive(HasQuery)]
#[diesel(table_name = posts)]
pub struct Post {
    pub id: i32,
    pub hash: String,
    pub path: Option<String>,
    pub downloaded: bool,
    pub artist_id: i32,
    pub post_id: i32,
    pub file_url: String,
}

#[derive(Insertable)]
#[diesel(table_name = posts)]
pub struct NewPost<'a> {
    pub hash: &'a str,
    pub artist_id: i32,
    pub post_id: i32,
    pub file_url: &'a str,
    pub downloaded: bool,
}
