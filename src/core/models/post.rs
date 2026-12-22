use crate::core::schema::posts;

use diesel::prelude::*;
#[derive(HasQuery)]
#[diesel(table_name = posts)]
pub struct Post {
    pub id: i32,
    pub hash: String,
    pub path: Option<String>,
    pub downloaded: bool,
}

#[derive(Insertable)]
#[diesel(table_name = posts)]
pub struct NewPost<'a> {
    pub hash: &'a str,
}
