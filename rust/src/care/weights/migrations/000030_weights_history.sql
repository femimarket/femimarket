CREATE TABLE IF NOT EXISTS weights_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    weight_min_same_client_gap_mins INTEGER NOT NULL,
    weight_penalty_non_preferred_worker INTEGER NOT NULL,
    weight_penalty_partial_double_up INTEGER NOT NULL,
    weight_penalty_per_minute_early_leave INTEGER NOT NULL,
    weight_penalty_per_minute_late INTEGER NOT NULL,
    weight_penalty_per_minute_permissioned_stretch INTEGER NOT NULL,
    weight_penalty_per_minute_start_moved INTEGER NOT NULL,
    weight_penalty_per_minute_travel INTEGER NOT NULL,
    weight_penalty_per_taxi_journey INTEGER NOT NULL,
    weight_penalty_uncovered_high_priority_multiplier REAL NOT NULL,
    weight_penalty_uncovered_visit INTEGER NOT NULL,
    weight_solver_max_seconds INTEGER NOT NULL,
    weight_solver_workers INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    history_id INTEGER NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS weights_history AFTER UPDATE ON weights FOR EACH ROW BEGIN
    INSERT INTO weights_history (weight_min_same_client_gap_mins, weight_penalty_non_preferred_worker, weight_penalty_partial_double_up, weight_penalty_per_minute_early_leave, weight_penalty_per_minute_late, weight_penalty_per_minute_permissioned_stretch, weight_penalty_per_minute_start_moved, weight_penalty_per_minute_travel, weight_penalty_per_taxi_journey, weight_penalty_uncovered_high_priority_multiplier, weight_penalty_uncovered_visit, weight_solver_max_seconds, weight_solver_workers, reason, created_by, updated_by, created_at, updated_at, history_id) VALUES (OLD.weight_min_same_client_gap_mins, OLD.weight_penalty_non_preferred_worker, OLD.weight_penalty_partial_double_up, OLD.weight_penalty_per_minute_early_leave, OLD.weight_penalty_per_minute_late, OLD.weight_penalty_per_minute_permissioned_stretch, OLD.weight_penalty_per_minute_start_moved, OLD.weight_penalty_per_minute_travel, OLD.weight_penalty_per_taxi_journey, OLD.weight_penalty_uncovered_high_priority_multiplier, OLD.weight_penalty_uncovered_visit, OLD.weight_solver_max_seconds, OLD.weight_solver_workers, OLD.reason, OLD.created_by, OLD.updated_by, OLD.created_at, OLD.updated_at, OLD.id);
    UPDATE weights SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id AND NEW.updated_at = OLD.updated_at;
END;
