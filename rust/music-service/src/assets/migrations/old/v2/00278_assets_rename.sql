BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'music' AND TABLE_NAME = 'assets' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE music.assets_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE music.assets;
        RENAME TABLE music.assets_new TO music.assets;
    END IF;
END;
