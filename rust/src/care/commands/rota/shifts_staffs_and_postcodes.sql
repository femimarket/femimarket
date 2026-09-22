BEGIN NOT ATOMIC
    SELECT id, service_user_id, parent_id, availability, shift_type, earliest_start, latest_start, ideal_start,
        permissioned_from, permissioned_to, duration_mins, max_late_mins, start_time, end_time,
        weight, max_early_leave_min, staffs_early_leave_count, gender, staff1_id, staff2_id,
        staffs_required, status, reason, created_by, updated_by, created_at, updated_at
    FROM care.shifts
    WHERE parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(availability));
    SELECT id, user_type, first_name, last_name, date_of_birth, address_line1, address_line2, town,
        postcode, country, company_id,
        monday_morning, monday_lunch, monday_tea, monday_evening, monday_night,
        tuesday_morning, tuesday_lunch, tuesday_tea, tuesday_evening, tuesday_night,
        wednesday_morning, wednesday_lunch, wednesday_tea, wednesday_evening, wednesday_night,
        thursday_morning, thursday_lunch, thursday_tea, thursday_evening, thursday_night,
        friday_morning, friday_lunch, friday_tea, friday_evening, friday_night,
        saturday_morning, saturday_lunch, saturday_tea, saturday_evening, saturday_night,
        sunday_morning, sunday_lunch, sunday_tea, sunday_evening, sunday_night,
        distinct_staff_per_day, staff_call_per_day, break_mins, break_required_after_mins,
        gender, transport, reason, created_by, updated_by, created_at, updated_at, matrix_id, username, NULL AS password
    FROM user.users
    WHERE id IN (
        SELECT whitelists.staff_id
        FROM care.whitelists
        JOIN care.shifts ON shifts.id = whitelists.shift_id
        WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
    );
    SELECT staffs.postcode AS from_postcode, service_users.postcode AS to_postcode
    FROM care.whitelists
    JOIN care.shifts ON shifts.id = whitelists.shift_id
    JOIN user.users AS staffs ON staffs.id = whitelists.staff_id
    JOIN user.users AS service_users ON service_users.id = shifts.service_user_id
    WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
        AND staffs.postcode <> service_users.postcode
    UNION
    SELECT service_users_a.postcode, service_users_b.postcode
    FROM care.whitelists AS whitelists_a
    JOIN care.shifts AS shifts_a ON shifts_a.id = whitelists_a.shift_id
    JOIN care.whitelists AS whitelists_b ON whitelists_b.staff_id = whitelists_a.staff_id
    JOIN care.shifts AS shifts_b ON shifts_b.id = whitelists_b.shift_id
    JOIN user.users AS service_users_a ON service_users_a.id = shifts_a.service_user_id
    JOIN user.users AS service_users_b ON service_users_b.id = shifts_b.service_user_id
    WHERE shifts_a.parent_id = :parent_id AND shifts_b.parent_id = :parent_id
        AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts_a.availability))
        AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts_b.availability))
        AND ADDTIME(shifts_a.earliest_start, SEC_TO_TIME(shifts_a.duration_mins * 60)) <= shifts_b.latest_start
        AND service_users_a.postcode <> service_users_b.postcode;
    SELECT country
    FROM user.users
    WHERE id = :parent_id;
    SELECT DISTINCT postcode
    FROM user.users
    WHERE id IN (
        SELECT shifts.service_user_id
        FROM care.shifts
        WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
        UNION
        SELECT whitelists.staff_id
        FROM care.whitelists
        JOIN care.shifts ON shifts.id = whitelists.shift_id
        WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
    );
    SELECT id, user_type, first_name, last_name, date_of_birth, address_line1, address_line2, town,
        postcode, country, company_id,
        monday_morning, monday_lunch, monday_tea, monday_evening, monday_night,
        tuesday_morning, tuesday_lunch, tuesday_tea, tuesday_evening, tuesday_night,
        wednesday_morning, wednesday_lunch, wednesday_tea, wednesday_evening, wednesday_night,
        thursday_morning, thursday_lunch, thursday_tea, thursday_evening, thursday_night,
        friday_morning, friday_lunch, friday_tea, friday_evening, friday_night,
        saturday_morning, saturday_lunch, saturday_tea, saturday_evening, saturday_night,
        sunday_morning, sunday_lunch, sunday_tea, sunday_evening, sunday_night,
        distinct_staff_per_day, staff_call_per_day, break_mins, break_required_after_mins,
        gender, transport, reason, created_by, updated_by, created_at, updated_at, matrix_id, username, NULL AS password
    FROM user.users
    WHERE id IN (
        SELECT shifts.service_user_id
        FROM care.shifts
        WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
    );
    SELECT whitelists.id, whitelists.staff_id, whitelists.shift_id, whitelists.reason, whitelists.created_by,
        whitelists.updated_by, whitelists.created_at, whitelists.updated_at
    FROM care.whitelists
    JOIN care.shifts ON shifts.id = whitelists.shift_id
    WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability));
    SELECT prefers.id, prefers.staff_id, prefers.shift_id, prefers.reason, prefers.created_by,
        prefers.updated_by, prefers.created_at, prefers.updated_at
    FROM care.prefers
    JOIN care.shifts ON shifts.id = prefers.shift_id
    WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability));
    SELECT holidays.id, holidays.staff_id, holidays.availability, holidays.is_on, holidays.reason,
        holidays.created_by, holidays.updated_by, holidays.created_at, holidays.updated_at
    FROM care.holidays
    WHERE JSON_CONTAINS(:availabilities, JSON_QUOTE(holidays.availability))
        AND holidays.staff_id IN (
            SELECT whitelists.staff_id
            FROM care.whitelists
            JOIN care.shifts ON shifts.id = whitelists.shift_id
            WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
        );
    SELECT bans.id, bans.staff1_id, bans.staff2_id, bans.reason, bans.created_by, bans.updated_by,
        bans.created_at, bans.updated_at
    FROM care.bans
    WHERE bans.staff1_id IN (
            SELECT whitelists.staff_id
            FROM care.whitelists
            JOIN care.shifts ON shifts.id = whitelists.shift_id
            WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
        )
        AND bans.staff2_id IN (
            SELECT whitelists.staff_id
            FROM care.whitelists
            JOIN care.shifts ON shifts.id = whitelists.shift_id
            WHERE shifts.parent_id = :parent_id AND JSON_CONTAINS(:availabilities, JSON_QUOTE(shifts.availability))
        );
    SELECT id, weight_min_same_client_gap_mins, weight_penalty_non_preferred_worker, weight_penalty_partial_double_up,
        weight_penalty_per_minute_early_leave, weight_penalty_per_minute_late,
        weight_penalty_per_minute_permissioned_stretch, weight_penalty_per_minute_start_moved,
        weight_penalty_per_minute_travel, weight_penalty_per_taxi_journey,
        weight_penalty_uncovered_high_priority_multiplier, weight_penalty_uncovered_visit,
        weight_solver_max_seconds, weight_solver_workers, reason, created_by, updated_by, created_at, updated_at
    FROM care.weights;
END
