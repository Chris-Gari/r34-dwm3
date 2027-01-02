use crate::core::models::post::{NewPost, Post};
use crate::core::schema::posts;
use color_eyre::Result;
use color_eyre::eyre::eyre;
use color_eyre::eyre::{Ok, OptionExt};
use diesel::prelude::*;
pub struct PostService<'a> {
    conn: &'a mut SqliteConnection,
}

impl<'a> PostService<'a> {
    pub fn new(conn: &'a mut SqliteConnection) -> Self {
        PostService { conn }
    }

    pub fn create_post(
        &mut self,
        hash: &str,
        artist_id: i32,
        file_url: &str,
        post_id: i32,
    ) -> Result<Post> {
        let new_post = NewPost {
            hash,
            artist_id,
            file_url,
            post_id,
            downloaded: false,
        };
        let ret = diesel::insert_into(posts::table)
            .values(new_post)
            .returning(Post::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }

    pub fn create_posts(&mut self, new_posts: Vec<NewPost>) -> Result<Vec<Post>> {
        Ok(diesel::insert_or_ignore_into(posts::table)
            .values(new_posts)
            .returning(Post::as_returning())
            .get_results(self.conn)?)
    }

    pub fn mark_downloaded(&mut self, id: i32, path: &str) -> Result<Post> {
        let ret = diesel::update(posts::table)
            .filter(posts::id.eq(id))
            .set((posts::downloaded.eq(true), posts::path.eq(path)))
            .returning(Post::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }

    pub fn get_post_by_hash(&mut self, hash: &str) -> Result<Post> {
        let mut ret: Vec<Post> = posts::table.filter(posts::hash.eq(hash)).load(self.conn)?;
        let count = ret.iter().count();
        if count > 1 {
            Err(eyre!("Found more than 1 posts with this hash: {hash}"))
        } else if count < 1 {
            Err(eyre!("Found no post with this hash: {hash}"))
        } else {
            Ok(ret
                .pop()
                .ok_or_eyre("Something went wrong fetching this post with hash: {hash}"))?
        }
    }

    pub fn get_post_by_id(&mut self, id: i32) -> Result<Post> {
        let mut ret: Vec<Post> = posts::table.filter(posts::id.eq(id)).load(self.conn)?;
        let count = ret.iter().count();
        if count > 1 {
            Err(eyre!("Found more than 1 posts with this ID: {id}"))
        } else if count < 1 {
            Err(eyre!("Found no post with this ID: {id}"))
        } else {
            Ok(ret
                .pop()
                .ok_or_eyre("Something went wrong fetching this post with ID: {id}"))?
        }
    }

    pub fn get_undownloaded(&mut self, artist_id: i32) -> Result<Vec<Post>> {
        Ok(posts::table
            .filter(
                posts::artist_id
                    .eq(artist_id)
                    .and(posts::downloaded.eq(false)),
            )
            .load(self.conn)?)
    }
}
