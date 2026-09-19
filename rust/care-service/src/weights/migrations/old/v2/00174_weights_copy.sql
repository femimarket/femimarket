BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weights' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weights_new;
        CREATE TABLE care.weights_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            weight_min_same_client_gap_mins INT NOT NULL,
            weight_penalty_non_preferred_worker INT NOT NULL,
            weight_penalty_partial_double_up INT NOT NULL,
            weight_penalty_per_minute_early_leave INT NOT NULL,
            weight_penalty_per_minute_late INT NOT NULL,
            weight_penalty_per_minute_permissioned_stretch INT NOT NULL,
            weight_penalty_per_minute_start_moved INT NOT NULL,
            weight_penalty_per_minute_travel INT NOT NULL,
            weight_penalty_per_taxi_journey INT NOT NULL,
            weight_penalty_uncovered_high_priority_multiplier DOUBLE NOT NULL,
            weight_penalty_uncovered_visit INT NOT NULL,
            weight_solver_max_seconds INT NOT NULL,
            weight_solver_workers INT NOT NULL,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            KEY `fk-weights-created_by` (created_by),
            KEY `fk-weights-updated_by` (updated_by)
        );
        INSERT INTO care.weights_new (weight_min_same_client_gap_mins, weight_penalty_non_preferred_worker, weight_penalty_partial_double_up, weight_penalty_per_minute_early_leave, weight_penalty_per_minute_late, weight_penalty_per_minute_permissioned_stretch, weight_penalty_per_minute_start_moved, weight_penalty_per_minute_travel, weight_penalty_per_taxi_journey, weight_penalty_uncovered_high_priority_multiplier, weight_penalty_uncovered_visit, weight_solver_max_seconds, weight_solver_workers, reason, created_at, updated_at, old_created_by, old_updated_by) SELECT weight_min_same_client_gap_mins, weight_penalty_non_preferred_worker, weight_penalty_partial_double_up, weight_penalty_per_minute_early_leave, weight_penalty_per_minute_late, weight_penalty_per_minute_permissioned_stretch, weight_penalty_per_minute_start_moved, weight_penalty_per_minute_travel, weight_penalty_per_taxi_journey, weight_penalty_uncovered_high_priority_multiplier, weight_penalty_uncovered_visit, weight_solver_max_seconds, weight_solver_workers, reason, created_at, updated_at, created_by, updated_by FROM care.weights ORDER BY id;
    END IF;
END;
