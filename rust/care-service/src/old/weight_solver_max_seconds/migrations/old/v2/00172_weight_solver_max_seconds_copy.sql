BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_solver_max_seconds' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weight_solver_max_seconds_new;
        CREATE TABLE care.weight_solver_max_seconds_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            seconds INT NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-weight_solver_max_seconds-user_id` (user_id)
        );
        INSERT INTO care.weight_solver_max_seconds_new (id, seconds, note, created_at, old_user_id) SELECT id, seconds, note, created_at, user_id FROM care.weight_solver_max_seconds;
    END IF;
END;
