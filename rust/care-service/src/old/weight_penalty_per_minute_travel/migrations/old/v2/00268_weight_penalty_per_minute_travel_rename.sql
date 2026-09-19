BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_per_minute_travel' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_penalty_per_minute_travel_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.weight_penalty_per_minute_travel;
        RENAME TABLE care.weight_penalty_per_minute_travel_new TO care.weight_penalty_per_minute_travel;
    END IF;
END;
