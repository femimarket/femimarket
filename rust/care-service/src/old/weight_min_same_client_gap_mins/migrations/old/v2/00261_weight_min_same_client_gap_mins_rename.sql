BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_min_same_client_gap_mins' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_min_same_client_gap_mins_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.weight_min_same_client_gap_mins;
        RENAME TABLE care.weight_min_same_client_gap_mins_new TO care.weight_min_same_client_gap_mins;
    END IF;
END;
