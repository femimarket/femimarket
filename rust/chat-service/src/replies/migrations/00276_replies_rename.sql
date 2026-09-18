BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'chat' AND TABLE_NAME = 'replies' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE chat.replies_new
            MODIFY COLUMN post_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_post_id,
            DROP COLUMN old_user_id;
        DROP TABLE chat.replies;
        RENAME TABLE chat.replies_new TO chat.replies;
    END IF;
END;
