CREATE TABLE IF NOT EXISTS whitelists_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    staff_id INTEGER NOT NULL,
    shift_id INTEGER NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS whitelists_history AFTER UPDATE ON whitelists FOR EACH ROW BEGIN
    INSERT INTO whitelists_history (created_at, updated_at, reason, created_by, updated_by, staff_id, shift_id, history_id) VALUES (OLD.created_at, OLD.updated_at, OLD.reason, OLD.created_by, OLD.updated_by, OLD.staff_id, OLD.shift_id, OLD.id);
    UPDATE whitelists SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
