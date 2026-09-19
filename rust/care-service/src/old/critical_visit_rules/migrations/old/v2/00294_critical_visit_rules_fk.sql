ALTER TABLE care.critical_visit_rules
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (client_id) REFERENCES care.clients (id),
    ADD CONSTRAINT `fk-critical_visit_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
