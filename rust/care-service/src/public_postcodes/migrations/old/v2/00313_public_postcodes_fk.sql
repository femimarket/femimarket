ALTER TABLE care.public_postcodes
    ADD CONSTRAINT `fk-public_postcodes-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
