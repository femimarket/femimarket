BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'preferences' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.preferences_new;
        CREATE TABLE care.preferences_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            client_id INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY client_id (client_id),
            KEY `fk-preferences-user_id` (user_id)
        );
        INSERT INTO care.preferences_new (id, client_id, from_date, `to_date`, note, created_at, updated_note, updated_at, old_user_id) SELECT id, client_id, from_date, `to_date`, note, created_at, updated_note, updated_at, user_id FROM care.preferences;
    END IF;
END;
