CREATE TABLE IF NOT EXISTS shifts_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL,
    service_user_id INTEGER NOT NULL,
    availability TEXT NOT NULL,
    earliest_start TEXT,
    latest_start TEXT,
    ideal_start TEXT,
    permissioned_from TEXT,
    permissioned_to TEXT,
    duration_mins INTEGER,
    max_late_mins INTEGER,
    staff1_id INTEGER,
    staff2_id INTEGER,
    staffs_required INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    updated_at TEXT NOT NULL,
    weight INTEGER NOT NULL,
    gender TEXT,
    staffs_early_leave_count INTEGER NOT NULL,
    max_early_leave_min INTEGER NOT NULL,
    status TEXT NOT NULL,
    start_time TEXT,
    end_time TEXT,
    parent_id INTEGER NOT NULL,
    shift_type TEXT,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS shifts_history AFTER UPDATE ON shifts FOR EACH ROW BEGIN
    INSERT INTO shifts_history (created_at, service_user_id, availability, earliest_start, latest_start, ideal_start, permissioned_from, permissioned_to, duration_mins, max_late_mins, staff1_id, staff2_id, staffs_required, reason, created_by, updated_by, updated_at, weight, gender, staffs_early_leave_count, max_early_leave_min, status, start_time, end_time, parent_id, shift_type, history_id) VALUES (OLD.created_at, OLD.service_user_id, OLD.availability, OLD.earliest_start, OLD.latest_start, OLD.ideal_start, OLD.permissioned_from, OLD.permissioned_to, OLD.duration_mins, OLD.max_late_mins, OLD.staff1_id, OLD.staff2_id, OLD.staffs_required, OLD.reason, OLD.created_by, OLD.updated_by, OLD.updated_at, OLD.weight, OLD.gender, OLD.staffs_early_leave_count, OLD.max_early_leave_min, OLD.status, OLD.start_time, OLD.end_time, OLD.parent_id, OLD.shift_type, OLD.id);
    UPDATE shifts SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
