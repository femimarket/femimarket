BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_penalty_uncovered_visit DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_uncovered_visit-user_id`;
    END IF;
END;
