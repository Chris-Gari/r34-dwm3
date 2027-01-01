use crate::core::schema::round_robin;
use diesel::prelude::*;

#[derive(HasQuery)]
#[diesel(table_name = round_robin)]
pub struct RoundRobin {
    pub queue: String,
    pub current_artist_id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = round_robin)]
pub struct NewRoundRobin {
    pub queue: String,
    pub current_artist_id: i32,
}
