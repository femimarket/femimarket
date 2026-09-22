CREATE TABLE IF NOT EXISTS holidays_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    staff_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    availability TEXT NOT NULL,
    is_on INTEGER NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS holidays_history AFTER UPDATE ON holidays FOR EACH ROW BEGIN
    INSERT INTO holidays_history (created_at, updated_at, staff_id, reason, created_by, updated_by, availability, is_on, history_id) VALUES (OLD.created_at, OLD.updated_at, OLD.staff_id, OLD.reason, OLD.created_by, OLD.updated_by, OLD.availability, OLD.is_on, OLD.id);
    UPDATE holidays SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
