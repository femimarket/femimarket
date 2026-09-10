BEGIN NOT ATOMIC
    DECLARE management BOOL;
    SET management = EXISTS (SELECT 1 FROM care.users WHERE matrix_id = :matrix_id AND user_type = 'Management');
    SELECT
        id,
        user_type,
        IF(management, first_name, NULL) AS first_name,
        IF(management, last_name, NULL) AS last_name,
        IF(management, date_of_birth, NULL) AS date_of_birth,
        IF(management, address_line1, NULL) AS address_line1,
        IF(management, address_line2, NULL) AS address_line2,
        IF(management, town, NULL) AS town,
        IF(management, postcode, NULL) AS postcode,
        IF(management, country, NULL) AS country,
        IF(management, matrix_id, NULL) AS matrix_id,
        company_id,
        monday_morning, monday_lunch, monday_tea, monday_evening, monday_night,
        tuesday_morning, tuesday_lunch, tuesday_tea, tuesday_evening, tuesday_night,
        wednesday_morning, wednesday_lunch, wednesday_tea, wednesday_evening, wednesday_night,
        thursday_morning, thursday_lunch, thursday_tea, thursday_evening, thursday_night,
        friday_morning, friday_lunch, friday_tea, friday_evening, friday_night,
        saturday_morning, saturday_lunch, saturday_tea, saturday_evening, saturday_night,
        sunday_morning, sunday_lunch, sunday_tea, sunday_evening, sunday_night,
        distinct_staff_per_day, staff_call_per_day, break_mins, break_required_after_mins, gender, transport,
        reason,
        created_by,
        updated_by,
        created_at,
        updated_at
    FROM care.users AS listed
    WHERE user_type = 'Candidate'
      AND EXISTS (SELECT 1 FROM care.users AS caller WHERE caller.matrix_id = :matrix_id AND caller.company_id <=> listed.company_id);
END
