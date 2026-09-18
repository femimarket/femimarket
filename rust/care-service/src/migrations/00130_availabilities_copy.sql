BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'availabilities' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.availabilities_new;
        CREATE TABLE care.availabilities_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff_id INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            start_time TIME NOT NULL,
            end_time TIME NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            approved_note VARCHAR(255) NULL,
            approved TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY `fk-availabilities-user_id` (user_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.availabilities_new (id, staff_id, from_date, `to_date`, start_time, end_time, note, created_at, updated_note, updated_at, approved_note, approved, old_user_id) SELECT id, staff_id, from_date, `to_date`, start_time, end_time, note, created_at, updated_note, updated_at, approved_note, approved, user_id FROM care.availabilities;
    END IF;
END;
