BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'banned_double_ups' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.banned_double_ups_new;
        CREATE TABLE care.banned_double_ups_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff_id INT NOT NULL,
            partner_id INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            updated_note VARCHAR(255) NULL,
            updated_at TIMESTAMP NULL,
            old_user_id UUID NULL,
            KEY `fk-banned_double_ups-user_id` (user_id),
            KEY partner_id (partner_id),
            KEY staff_id (staff_id)
        );
        INSERT INTO care.banned_double_ups_new (id, staff_id, partner_id, from_date, `to_date`, note, created_at, updated_note, updated_at, old_user_id) SELECT id, staff_id, partner_id, from_date, `to_date`, note, created_at, updated_note, updated_at, user_id FROM care.banned_double_ups;
    END IF;
END;
