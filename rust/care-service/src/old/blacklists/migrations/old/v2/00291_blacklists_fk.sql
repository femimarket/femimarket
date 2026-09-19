ALTER TABLE care.blacklists
    ADD CONSTRAINT `fk-blacklists-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
