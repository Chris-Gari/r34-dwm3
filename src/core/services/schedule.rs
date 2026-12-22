use crate::core::models::schedule::{NewSchedule, Schedule};
use crate::core::schema::schedule;
use color_eyre::Result;
use diesel::prelude::*;

pub struct ScheduleService<'a> {
    conn: &'a mut SqliteConnection,
}

impl ScheduleService<'_> {
    pub fn new<'a>(conn: &'a mut SqliteConnection) -> ScheduleService {
        ScheduleService { conn }
    }

    pub fn create_schedule(&mut self, artist_id: i32) -> Result<Schedule> {
        let new_schedule = NewSchedule { artist_id };
        let ret = diesel::insert_into(schedule::table)
            .values(new_schedule)
            .returning(Schedule::as_returning())
            .get_result(self.conn)?;
        Ok(ret)
    }
}
