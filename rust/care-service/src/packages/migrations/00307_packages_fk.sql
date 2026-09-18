ALTER TABLE care.packages
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (client_id) REFERENCES care.clients (id),
    ADD CONSTRAINT `fk-packages-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
