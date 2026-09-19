ALTER TABLE music.assets
    ADD CONSTRAINT assets_user_id FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
