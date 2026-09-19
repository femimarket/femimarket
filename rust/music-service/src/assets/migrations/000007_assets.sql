CREATE TABLE IF NOT EXISTS assets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    asset_type TEXT NOT NULL CHECK (asset_type IN ('Song', 'Instrumental', 'FrontCover', 'Protagonist', 'Scene', 'Video')),
    FOREIGN KEY (user_id) REFERENCES users (id)
) STRICT;
