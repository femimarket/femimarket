BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'experience' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.experience_new;
        CREATE TABLE care.experience_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            user_id INT NULL,
            staff_id INT NULL,
            note VARCHAR(255) NOT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-experience-user_id` (user_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.experience_new (id, staff_id, note, created_at, old_user_id) SELECT id, staff_id, note, created_at, user_id FROM care.experience;
    END IF;
END;
