BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'carer_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.carer_rules_new;
        CREATE TABLE care.carer_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            shift_id INT NULL,
            requires_gender VARCHAR(255) NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            cancelled_note VARCHAR(255) NULL,
            cancelled_at TIMESTAMP NULL,
            old_shift_id UUID NULL,
            old_user_id UUID NULL,
            KEY `fk-carer_rules-shift_id` (shift_id),
            KEY `fk-carer_rules-user_id` (user_id)
        );
        INSERT INTO care.carer_rules_new (id, requires_gender, note, created_at, cancelled_note, cancelled_at, old_shift_id, old_user_id) SELECT id, requires_gender, note, created_at, cancelled_note, cancelled_at, shift_id, user_id FROM care.carer_rules;
    END IF;
END;
