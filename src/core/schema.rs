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
        artist_id -> Integer,
        post_id -> Integer,
        file_url -> Text,
    }
}

diesel::table! {
    round_robin (queue) {
        queue -> Text,
        current_artist_id -> Integer,
    }
}

diesel::joinable!(posts -> artists (artist_id));
diesel::joinable!(round_robin -> artists (current_artist_id));

diesel::allow_tables_to_appear_in_same_query!(artists, posts, round_robin,);
