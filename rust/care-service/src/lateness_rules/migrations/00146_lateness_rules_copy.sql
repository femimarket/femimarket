BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'lateness_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.lateness_rules_new;
        CREATE TABLE care.lateness_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            client_id INT NOT NULL,
            max_late_mins INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY client_id (client_id),
            KEY `fk-lateness_rules-user_id` (user_id)
        );
        INSERT INTO care.lateness_rules_new (id, client_id, max_late_mins, from_date, `to_date`, note, created_at, updated_note, updated_at, old_user_id) SELECT id, client_id, max_late_mins, from_date, `to_date`, note, created_at, updated_note, updated_at, user_id FROM care.lateness_rules;
    END IF;
END;
