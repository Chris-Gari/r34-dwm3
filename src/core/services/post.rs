use crate::core::models::post::{NewPost, Post};
use crate::core::schema::posts;
use color_eyre::Result;
use diesel::prelude::*;

pub struct PostService<'a> {
    conn: &'a mut SqliteConnection,
}

impl PostService<'_> {
    pub fn new<'a>(conn: &'a mut SqliteConnection) -> PostService {
        PostService { conn }
    }

    pub fn create_post(&mut self, hash: &str) -> Result<Post> {
        let new_post = NewPost { hash };
        let ret = diesel::insert_into(posts::table)
            .values(new_post)
            .returning(Post::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }
}
