BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.back_to_back_rules_new;
        CREATE TABLE care.back_to_back_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            shift1_id INT NULL,
            shift2_id INT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_shift1_id UUID NULL,
            old_shift2_id UUID NULL,
            old_user_id UUID NULL,
            KEY `fk-back_to_back_rules-shift1_id` (shift1_id),
            KEY `fk-back_to_back_rules-shift2_id` (shift2_id),
            KEY `fk-back_to_back_rules-user_id` (user_id)
        );
        INSERT INTO care.back_to_back_rules_new (id, note, created_at, old_shift1_id, old_shift2_id, old_user_id) SELECT id, note, created_at, shift1_id, shift2_id, user_id FROM care.back_to_back_rules;
    END IF;
END;
