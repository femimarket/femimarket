ALTER TABLE care.rota
    ADD CONSTRAINT `fk-rota-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
