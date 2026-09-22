CREATE TABLE IF NOT EXISTS posts_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    body TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS posts_history AFTER UPDATE ON posts FOR EACH ROW BEGIN
    INSERT INTO posts_history (created_at, updated_at, user_id, body, history_id) VALUES (OLD.created_at, OLD.updated_at, OLD.user_id, OLD.body, OLD.id);
    UPDATE posts SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
