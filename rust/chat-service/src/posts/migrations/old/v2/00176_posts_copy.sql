BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'chat' AND TABLE_NAME = 'posts' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS chat.posts_new;
        CREATE TABLE chat.posts_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            user_id INT NULL,
            body TEXT NOT NULL,
            old_id UUID NULL,
            old_user_id UUID NULL,
            KEY posts_user_id (user_id)
        );
        INSERT INTO chat.posts_new (created_at, updated_at, body, old_id, old_user_id) SELECT created_at, updated_at, body, id, user_id FROM chat.posts ORDER BY id;
    END IF;
END;
