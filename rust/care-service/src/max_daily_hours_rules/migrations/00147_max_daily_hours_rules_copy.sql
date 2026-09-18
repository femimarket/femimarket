BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'max_daily_hours_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.max_daily_hours_rules_new;
        CREATE TABLE care.max_daily_hours_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff_id INT NOT NULL,
            max_minutes INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY `fk-max_daily_hours_rules-user_id` (user_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.max_daily_hours_rules_new (id, staff_id, max_minutes, from_date, `to_date`, note, created_at, updated_note, updated_at, old_user_id) SELECT id, staff_id, max_minutes, from_date, `to_date`, note, created_at, updated_note, updated_at, user_id FROM care.max_daily_hours_rules;
    END IF;
END;
