BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'gender_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.gender_rules_new;
        CREATE TABLE care.gender_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            requires_gender VARCHAR(255) NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-gender_rules-user_id` (user_id)
        );
        INSERT INTO care.gender_rules_new (id, requires_gender, note, created_at, old_user_id) SELECT id, requires_gender, note, created_at, user_id FROM care.gender_rules;
    END IF;
END;
