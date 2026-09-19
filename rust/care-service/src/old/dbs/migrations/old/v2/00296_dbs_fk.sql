ALTER TABLE care.dbs
    ADD CONSTRAINT `fk-dbs-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
