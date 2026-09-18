BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'early_leave_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.early_leave_rules_new;
        CREATE TABLE care.early_leave_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            shift_id INT NULL,
            max_early_leave_mins INT NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_shift_id UUID NULL,
            old_user_id UUID NULL,
            KEY `fk-early_leave_rules-shift_id` (shift_id),
            KEY `fk-early_leave_rules-user_id` (user_id)
        );
        INSERT INTO care.early_leave_rules_new (id, max_early_leave_mins, note, created_at, old_shift_id, old_user_id) SELECT id, max_early_leave_mins, note, created_at, shift_id, user_id FROM care.early_leave_rules;
    END IF;
END;
