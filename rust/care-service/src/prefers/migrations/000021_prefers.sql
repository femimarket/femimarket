CREATE TABLE IF NOT EXISTS prefers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    staff_id INTEGER NOT NULL,
    shift_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (created_by) REFERENCES users (id),
    FOREIGN KEY (shift_id) REFERENCES shifts (id),
    FOREIGN KEY (staff_id) REFERENCES users (id),
    FOREIGN KEY (updated_by) REFERENCES users (id)
) STRICT;
