BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_non_preferred_worker' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weight_penalty_non_preferred_worker_new;
        CREATE TABLE care.weight_penalty_non_preferred_worker_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            penalty INT NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-weight_penalty_non_preferred_worker-user_id` (user_id)
        );
        INSERT INTO care.weight_penalty_non_preferred_worker_new (id, penalty, note, created_at, old_user_id) SELECT id, penalty, note, created_at, user_id FROM care.weight_penalty_non_preferred_worker;
    END IF;
END;
