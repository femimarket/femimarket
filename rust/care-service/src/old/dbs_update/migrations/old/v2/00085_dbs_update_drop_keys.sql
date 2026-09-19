BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'dbs' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.dbs_update DROP FOREIGN KEY IF EXISTS `1`;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.dbs_update DROP FOREIGN KEY IF EXISTS `fk-dbs_update-user_id`;
    END IF;
END;
