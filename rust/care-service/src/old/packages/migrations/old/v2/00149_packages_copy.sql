BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'packages' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.packages_new;
        CREATE TABLE care.packages_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            client_id INT NOT NULL,
            monday BOOLEAN NOT NULL,
            tuesday BOOLEAN NOT NULL,
            wednesday BOOLEAN NOT NULL,
            thursday BOOLEAN NOT NULL,
            friday BOOLEAN NOT NULL,
            saturday BOOLEAN NOT NULL,
            sunday BOOLEAN NOT NULL,
            morning BOOLEAN NOT NULL,
            lunch BOOLEAN NOT NULL,
            tea BOOLEAN NOT NULL,
            evening BOOLEAN NOT NULL,
            night BOOLEAN NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY client_id (client_id),
            KEY `fk-packages-user_id` (user_id)
        );
        INSERT INTO care.packages_new (id, client_id, monday, tuesday, wednesday, thursday, friday, saturday, sunday, morning, lunch, tea, evening, night, note, created_at, updated_note, updated_at, old_user_id) SELECT id, client_id, monday, tuesday, wednesday, thursday, friday, saturday, sunday, morning, lunch, tea, evening, night, note, created_at, updated_note, updated_at, user_id FROM care.packages;
    END IF;
END;
