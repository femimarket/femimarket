ALTER TABLE care.prospects
    ADD CONSTRAINT `fk-prospects-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
