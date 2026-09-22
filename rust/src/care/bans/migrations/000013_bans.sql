CREATE TABLE IF NOT EXISTS bans (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    staff1_id INTEGER NOT NULL,
    staff2_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (created_by) REFERENCES users (id),
    FOREIGN KEY (staff1_id) REFERENCES users (id),
    FOREIGN KEY (staff2_id) REFERENCES users (id),
    FOREIGN KEY (updated_by) REFERENCES users (id)
) STRICT;
