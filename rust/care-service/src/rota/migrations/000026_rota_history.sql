CREATE TABLE IF NOT EXISTS rota_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    from_date TEXT NOT NULL,
    to_date TEXT NOT NULL,
    wall_seconds REAL,
    note TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS rota_history AFTER UPDATE ON rota FOR EACH ROW BEGIN
    INSERT INTO rota_history (from_date, to_date, wall_seconds, note, user_id, created_at, history_id) VALUES (OLD.from_date, OLD.to_date, OLD.wall_seconds, OLD.note, OLD.user_id, OLD.created_at, OLD.id);
END;
