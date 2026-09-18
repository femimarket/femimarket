BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_solver_max_seconds' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_solver_max_seconds_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.weight_solver_max_seconds;
        RENAME TABLE care.weight_solver_max_seconds_new TO care.weight_solver_max_seconds;
    END IF;
END;
