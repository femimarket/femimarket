SELECT id, weight_min_same_client_gap_mins, weight_penalty_non_preferred_worker,
       weight_penalty_partial_double_up, weight_penalty_per_minute_early_leave,
       weight_penalty_per_minute_late, weight_penalty_per_minute_permissioned_stretch,
       weight_penalty_per_minute_start_moved, weight_penalty_per_minute_travel,
       weight_penalty_per_taxi_journey, weight_penalty_uncovered_high_priority_multiplier,
       weight_penalty_uncovered_visit, weight_solver_max_seconds, weight_solver_workers,
       reason, created_by, updated_by, created_at, updated_at
FROM care.weights
ORDER BY id DESC
LIMIT 1;
