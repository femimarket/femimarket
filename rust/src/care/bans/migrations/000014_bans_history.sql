CREATE TABLE IF NOT EXISTS bans_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    staff1_id INTEGER NOT NULL,
    staff2_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS bans_history AFTER UPDATE ON bans FOR EACH ROW BEGIN
    INSERT INTO bans_history (staff1_id, staff2_id, reason, created_by, updated_by, created_at, updated_at, history_id) VALUES (OLD.staff1_id, OLD.staff2_id, OLD.reason, OLD.created_by, OLD.updated_by, OLD.created_at, OLD.updated_at, OLD.id);
    UPDATE bans SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
