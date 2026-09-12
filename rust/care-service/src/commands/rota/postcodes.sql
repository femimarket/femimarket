SELECT staffs.postcode AS from_postcode, service_users.postcode AS to_postcode
FROM care.whitelists
JOIN care.shifts ON shifts.id = whitelists.shift_id
JOIN care.users AS staffs ON staffs.id = whitelists.staff_id
JOIN care.users AS service_users ON service_users.id = shifts.service_user_id
WHERE JSON_CONTAINS(:shift_ids, JSON_QUOTE(shifts.id))
    AND staffs.postcode <> service_users.postcode
UNION
SELECT service_users_a.postcode, service_users_b.postcode
FROM care.whitelists AS whitelists_a
JOIN care.shifts AS shifts_a ON shifts_a.id = whitelists_a.shift_id
JOIN care.whitelists AS whitelists_b ON whitelists_b.staff_id = whitelists_a.staff_id
JOIN care.shifts AS shifts_b ON shifts_b.id = whitelists_b.shift_id
JOIN care.users AS service_users_a ON service_users_a.id = shifts_a.service_user_id
JOIN care.users AS service_users_b ON service_users_b.id = shifts_b.service_user_id
WHERE JSON_CONTAINS(:shift_ids, JSON_QUOTE(shifts_a.id))
    AND JSON_CONTAINS(:shift_ids, JSON_QUOTE(shifts_b.id))
    AND ADDTIME(shifts_a.earliest_start, SEC_TO_TIME(shifts_a.duration_mins * 60)) <= shifts_b.latest_start
    AND service_users_a.postcode <> service_users_b.postcode;
