CREATE TABLE IF NOT EXISTS activity_links_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    activity_id TEXT NOT NULL,
    sub_activity_id TEXT NOT NULL,
    note TEXT NOT NULL,
    created_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS activity_links_history AFTER UPDATE ON activity_links FOR EACH ROW BEGIN
    INSERT INTO activity_links_history (activity_id, sub_activity_id, note, created_at, history_id) VALUES (OLD.activity_id, OLD.sub_activity_id, OLD.note, OLD.created_at, OLD.id);
END;
