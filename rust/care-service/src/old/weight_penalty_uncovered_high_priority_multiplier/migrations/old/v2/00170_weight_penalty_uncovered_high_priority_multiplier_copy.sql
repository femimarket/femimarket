BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_uncovered_high_priority_multiplier' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weight_penalty_uncovered_high_priority_multiplier_new;
        CREATE TABLE care.weight_penalty_uncovered_high_priority_multiplier_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            multiplier DOUBLE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` (user_id)
        );
        INSERT INTO care.weight_penalty_uncovered_high_priority_multiplier_new (id, multiplier, note, created_at, old_user_id) SELECT id, multiplier, note, created_at, user_id FROM care.weight_penalty_uncovered_high_priority_multiplier;
    END IF;
END;
