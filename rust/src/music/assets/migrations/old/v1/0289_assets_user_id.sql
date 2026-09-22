BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.TABLES WHERE TABLE_SCHEMA = 'music' AND TABLE_NAME = 'assets') THEN
        ALTER TABLE music.assets DROP FOREIGN KEY IF EXISTS `1`;
        ALTER TABLE music.assets DROP FOREIGN KEY IF EXISTS assets_ibfk_1;
        IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'music' AND TABLE_NAME = 'assets' AND COLUMN_NAME = 'user_id' AND DATA_TYPE = 'int') THEN
            ALTER TABLE music.assets MODIFY COLUMN user_id VARCHAR(255) NOT NULL;
            UPDATE music.assets JOIN care.users ON care.users.matrix_id = CAST(music.assets.user_id AS INT) SET music.assets.user_id = care.users.id;
        END IF;
        IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'music' AND TABLE_NAME = 'assets' AND COLUMN_NAME = 'user_id' AND DATA_TYPE = 'varchar') THEN
            ALTER TABLE music.assets MODIFY COLUMN user_id UUID NOT NULL;
        END IF;
        ALTER TABLE music.assets ADD CONSTRAINT assets_user_id FOREIGN KEY IF NOT EXISTS assets_user_id (user_id) REFERENCES user.users (id);
    END IF;
END;
