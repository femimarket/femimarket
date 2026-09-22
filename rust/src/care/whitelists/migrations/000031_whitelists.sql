CREATE TABLE IF NOT EXISTS whitelists (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    staff_id INTEGER NOT NULL,
    shift_id INTEGER NOT NULL,
    UNIQUE (staff_id, shift_id),
    FOREIGN KEY (created_by) REFERENCES users (id),
    FOREIGN KEY (shift_id) REFERENCES shifts (id),
    FOREIGN KEY (staff_id) REFERENCES users (id),
    FOREIGN KEY (updated_by) REFERENCES users (id)
) STRICT;
