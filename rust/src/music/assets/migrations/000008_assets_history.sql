CREATE TABLE IF NOT EXISTS assets_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    asset_type TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS assets_history AFTER UPDATE ON assets FOR EACH ROW BEGIN
    INSERT INTO assets_history (user_id, name, asset_type, history_id) VALUES (OLD.user_id, OLD.name, OLD.asset_type, OLD.id);
END;
