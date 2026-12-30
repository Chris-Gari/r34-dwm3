// @generated automatically by Diesel CLI.

diesel::table! {
    artists (id) {
        id -> Integer,
        name -> Text,
        stash_id -> Integer,
    }
}

diesel::table! {
    posts (id) {
        id -> Integer,
        hash -> Text,
        path -> Nullable<Text>,
        downloaded -> Bool,
    }
}

diesel::table! {
    schedule (id) {
        id -> Integer,
        artist_id -> Integer,
    }
}

diesel::joinable!(schedule -> artists (artist_id));

diesel::allow_tables_to_appear_in_same_query!(artists, posts, schedule,);
