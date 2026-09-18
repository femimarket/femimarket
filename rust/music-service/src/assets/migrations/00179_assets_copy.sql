BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'music' AND TABLE_NAME = 'assets' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS music.assets_new;
        CREATE TABLE music.assets_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            user_id INT NULL,
            name VARCHAR(255) NOT NULL,
            asset_type ENUM('Song', 'Instrumental', 'FrontCover', 'Protagonist', 'Scene', 'Video') NOT NULL,
            old_user_id UUID NULL,
            KEY assets_user_id (user_id)
        );
        INSERT INTO music.assets_new (name, asset_type, old_user_id) SELECT name, asset_type, user_id FROM music.assets ORDER BY id;
    END IF;
END;
