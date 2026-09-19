ALTER TABLE care.dbs_update
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (dbs_id) REFERENCES care.dbs (id),
    ADD CONSTRAINT `fk-dbs_update-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
