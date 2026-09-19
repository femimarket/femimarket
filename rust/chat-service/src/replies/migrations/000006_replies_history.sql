CREATE TABLE IF NOT EXISTS replies_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    post_id INTEGER NOT NULL,
    user_id INTEGER NOT NULL,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS replies_history AFTER UPDATE ON replies FOR EACH ROW BEGIN
    INSERT INTO replies_history (post_id, user_id, body, created_at, updated_at, history_id) VALUES (OLD.post_id, OLD.user_id, OLD.body, OLD.created_at, OLD.updated_at, OLD.id);
    UPDATE replies SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
