BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'chat' AND TABLE_NAME = 'posts' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE chat.posts_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_id,
            DROP COLUMN old_user_id;
        DROP TABLE chat.posts;
        RENAME TABLE chat.posts_new TO chat.posts;
    END IF;
END;
