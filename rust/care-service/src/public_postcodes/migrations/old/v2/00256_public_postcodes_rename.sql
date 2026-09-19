BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'public_postcodes' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.public_postcodes_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.public_postcodes;
        RENAME TABLE care.public_postcodes_new TO care.public_postcodes;
    END IF;
END;
