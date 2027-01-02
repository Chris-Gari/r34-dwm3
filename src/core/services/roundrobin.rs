use crate::core::models::roundrobin::{NewRoundRobin, RoundRobin};
use crate::core::schema::round_robin;
use color_eyre::Result;
use color_eyre::eyre::{Ok, OptionExt};
use diesel::prelude::*;

#[derive(Debug)]
pub enum Queue {
    Fetching,
    Downloading,
}

impl Queue {
    fn as_str(&self) -> &'static str {
        match self {
            Queue::Downloading => "downloading",
            Queue::Fetching => "fetching",
        }
    }
}

pub struct RoundRobinService<'a> {
    conn: &'a mut SqliteConnection,
}

impl<'a> RoundRobinService<'a> {
    pub fn new(conn: &'a mut SqliteConnection) -> Self {
        RoundRobinService { conn }
    }

    pub fn create_round_robin(
        &mut self,
        queue: &str,
        current_artist_id: i32,
    ) -> Result<RoundRobin> {
        let new_rr = NewRoundRobin {
            queue: queue.to_string(),
            current_artist_id,
        };
        let ret = diesel::insert_into(round_robin::table)
            .values(new_rr)
            .returning(RoundRobin::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }

    pub fn get_queue(&mut self, queue: Queue) -> Result<RoundRobin> {
        let mut ret = RoundRobin::query()
            .filter(round_robin::queue.eq(queue.as_str()))
            .load(self.conn)?;
        Ok(ret
            .pop()
            .ok_or_eyre(format!("Can't find queue: {}", queue.as_str()))?)
    }

    pub fn update_queue(&mut self, queue: Queue, current_artist_id: i32) -> Result<RoundRobin> {
        let ret = diesel::update(round_robin::table)
            .filter(round_robin::queue.eq(queue.as_str()))
            .set(round_robin::current_artist_id.eq(current_artist_id))
            .returning(RoundRobin::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }
}
