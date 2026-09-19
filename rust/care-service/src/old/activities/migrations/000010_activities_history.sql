CREATE TABLE IF NOT EXISTS activities_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    history_id TEXT NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS activities_history AFTER UPDATE ON activities FOR EACH ROW BEGIN
    INSERT INTO activities_history (history_id) VALUES (OLD.id);
END;
