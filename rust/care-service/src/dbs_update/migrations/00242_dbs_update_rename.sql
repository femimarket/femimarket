BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'dbs_update' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.dbs_update_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.dbs_update;
        RENAME TABLE care.dbs_update_new TO care.dbs_update;
    END IF;
END;
