    BEGIN NOT ATOMIC
    ALTER TABLE chat.posts DROP COLUMN IF EXISTS room_id;
    ALTER TABLE chat.posts DROP COLUMN IF EXISTS thread_id;
    ALTER TABLE chat.posts DROP COLUMN IF EXISTS parent_thread_id;
    ALTER TABLE chat.posts ADD COLUMN IF NOT EXISTS user_id UUID NOT NULL;
    ALTER TABLE chat.posts ADD COLUMN IF NOT EXISTS body TEXT NOT NULL;
    ALTER TABLE chat.posts ADD CONSTRAINT posts_user_id FOREIGN KEY IF NOT EXISTS posts_user_id (user_id) REFERENCES user.users (id);
END;
