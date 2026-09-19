BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'blacklists' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.blacklists_new;
        CREATE TABLE care.blacklists_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY `fk-blacklists-user_id` (user_id)
        );
        INSERT INTO care.blacklists_new (id, note, created_at, updated_note, updated_at, old_user_id) SELECT id, note, created_at, updated_note, updated_at, user_id FROM care.blacklists;
    END IF;
END;
