-- Your SQL goes here
CREATE TABLE artists (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "name" TEXT NOT NULL UNIQUE,
    stash_id INTEGER NOT NULL
);

CREATE TABLE posts (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "hash" TEXT NOT NULL UNIQUE,
    "path" TEXT,
    downloaded BOOLEAN NOT NULL DEFAULT 0,
    artist_id INTEGER NOT NULL,
    post_id INTEGER NOT NULL,
    file_url TEXT NOT NULL,

    FOREIGN KEY (artist_id)
        REFERENCES artists(id)
);

CREATE TABLE round_robin (
    queue TEXT NOT NULL PRIMARY KEY,
    current_artist_id INTEGER NOT NULL,

    FOREIGN KEY (current_artist_id)
        REFERENCES artists(id)
);

CREATE INDEX posts_artist_downloaded ON posts (artist_id, downloaded);
