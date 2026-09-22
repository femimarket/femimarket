CREATE TABLE IF NOT EXISTS public_postcodes (
    postcode_id TEXT NOT NULL PRIMARY KEY,
    public_postcode_id TEXT NOT NULL,
    note TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (public_postcode_id),
    FOREIGN KEY (user_id) REFERENCES users (id)
) STRICT;
