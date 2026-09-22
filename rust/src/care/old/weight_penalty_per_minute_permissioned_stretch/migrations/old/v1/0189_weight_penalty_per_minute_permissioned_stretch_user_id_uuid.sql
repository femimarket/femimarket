BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_per_minute_permissioned_stretch' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.weight_penalty_per_minute_permissioned_stretch MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_per_minute_permissioned_stretch' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.weight_penalty_per_minute_permissioned_stretch ADD CONSTRAINT `fk-weight_penalty_per_minute_permissioned_stretch-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_permissioned_stretch-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
