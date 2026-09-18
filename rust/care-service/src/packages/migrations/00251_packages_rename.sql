BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'packages' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.packages_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.packages;
        RENAME TABLE care.packages_new TO care.packages;
    END IF;
END;
