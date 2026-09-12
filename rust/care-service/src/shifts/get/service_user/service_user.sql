SELECT *
FROM care.shifts
WHERE service_user_id = :id
ORDER BY (availability + 0 - 1) MOD 5, availability;
