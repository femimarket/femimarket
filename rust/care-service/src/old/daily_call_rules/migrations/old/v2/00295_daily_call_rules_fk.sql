ALTER TABLE care.daily_call_rules
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (client_id) REFERENCES care.clients (id),
    ADD CONSTRAINT `fk-daily_call_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
