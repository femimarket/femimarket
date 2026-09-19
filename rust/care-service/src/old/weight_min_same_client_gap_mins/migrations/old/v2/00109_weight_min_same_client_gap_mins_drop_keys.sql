BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_min_same_client_gap_mins DROP FOREIGN KEY IF EXISTS `fk-weight_min_same_client_gap_mins-user_id`;
    END IF;
END;
