BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'chat' AND TABLE_NAME = 'replies' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS chat.replies_new;
        CREATE TABLE chat.replies_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            post_id INT NULL,
            user_id INT NULL,
            body TEXT NOT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            old_post_id UUID NULL,
            old_user_id UUID NULL,
            KEY post_id (post_id),
            KEY user_id (user_id)
        );
        INSERT INTO chat.replies_new (body, created_at, updated_at, old_post_id, old_user_id) SELECT body, created_at, updated_at, post_id, user_id FROM chat.replies ORDER BY id;
    END IF;
END;
