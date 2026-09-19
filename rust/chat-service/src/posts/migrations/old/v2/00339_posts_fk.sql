ALTER TABLE chat.posts
    ADD CONSTRAINT posts_user_id FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
