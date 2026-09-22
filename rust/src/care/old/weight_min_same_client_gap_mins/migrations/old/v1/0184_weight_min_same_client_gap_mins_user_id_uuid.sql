BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_min_same_client_gap_mins' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.weight_min_same_client_gap_mins MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_min_same_client_gap_mins' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.weight_min_same_client_gap_mins ADD CONSTRAINT `fk-weight_min_same_client_gap_mins-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_min_same_client_gap_mins-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
