BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'time_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.time_rules_new;
        CREATE TABLE care.time_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            client_id INT NOT NULL,
            earliest_start TIME NOT NULL,
            latest_start TIME NOT NULL,
            ideal_start TIME NULL,
            permissioned_from TIME NULL,
            permissioned_to TIME NULL,
            duration_mins INT NOT NULL,
            max_late_mins INT NOT NULL,
            call_type ENUM('breakfast30', 'breakfast45', 'breakfast60', 'lunch30', 'lunch45', 'lunch60', 'tea30', 'tea45', 'tea60', 'bedtime30', 'bedtime45', 'bedtime60', 'long_hours', 'waking_night', 'live_in') NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY client_id (client_id),
            KEY `fk-time_rules-user_id` (user_id)
        );
        INSERT INTO care.time_rules_new (id, client_id, earliest_start, latest_start, ideal_start, permissioned_from, permissioned_to, duration_mins, max_late_mins, call_type, note, created_at, old_user_id) SELECT id, client_id, earliest_start, latest_start, ideal_start, permissioned_from, permissioned_to, duration_mins, max_late_mins, call_type, note, created_at, user_id FROM care.time_rules;
    END IF;
END;
