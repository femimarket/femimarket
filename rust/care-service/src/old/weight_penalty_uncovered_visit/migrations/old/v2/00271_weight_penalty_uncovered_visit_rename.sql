BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_uncovered_visit' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_penalty_uncovered_visit_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.weight_penalty_uncovered_visit;
        RENAME TABLE care.weight_penalty_uncovered_visit_new TO care.weight_penalty_uncovered_visit;
    END IF;
END;
