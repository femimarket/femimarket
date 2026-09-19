ALTER TABLE care.gender_rules
    ADD CONSTRAINT `fk-gender_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
