use crate::core::schema::schedule;
use diesel::prelude::*;

#[derive(HasQuery)]
#[diesel(table_name = schedule)]
pub struct Schedule {
    pub id: i32,
    pub artist_id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = schedule)]
pub struct NewSchedule {
    pub artist_id: i32,
}
