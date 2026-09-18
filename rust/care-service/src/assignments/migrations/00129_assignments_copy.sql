BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'assignments' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.assignments_new;
        CREATE TABLE care.assignments_new (
            rota_id INT NOT NULL,
            shift_id INT NULL,
            staff_id INT NOT NULL,
            assignment_type_id VARCHAR(255) NOT NULL,
            start_time TIME NOT NULL,
            end_time TIME NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_shift_id UUID NULL,
            old_user_id UUID NULL,
            KEY assignment_type_id (assignment_type_id),
            KEY `fk-assignments-shift_id` (shift_id),
            KEY `fk-assignments-user_id` (user_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.assignments_new (rota_id, staff_id, assignment_type_id, start_time, end_time, note, created_at, old_shift_id, old_user_id) SELECT rota_id, staff_id, assignment_type_id, start_time, end_time, note, created_at, shift_id, user_id FROM care.assignments;
    END IF;
END;
