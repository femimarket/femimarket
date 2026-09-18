BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'supervisions' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.supervisions_new;
        CREATE TABLE care.supervisions_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff_id INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-supervisions-user_id` (user_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.supervisions_new (id, staff_id, from_date, `to_date`, note, created_at, old_user_id) SELECT id, staff_id, from_date, `to_date`, note, created_at, user_id FROM care.supervisions;
    END IF;
END;
