CREATE TABLE IF NOT EXISTS prefers_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    staff_id INTEGER NOT NULL,
    shift_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS prefers_history AFTER UPDATE ON prefers FOR EACH ROW BEGIN
    INSERT INTO prefers_history (staff_id, shift_id, reason, created_by, updated_by, created_at, updated_at, history_id) VALUES (OLD.staff_id, OLD.shift_id, OLD.reason, OLD.created_by, OLD.updated_by, OLD.created_at, OLD.updated_at, OLD.id);
    UPDATE prefers SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
