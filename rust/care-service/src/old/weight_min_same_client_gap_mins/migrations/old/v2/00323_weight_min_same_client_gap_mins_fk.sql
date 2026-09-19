ALTER TABLE care.weight_min_same_client_gap_mins
    ADD CONSTRAINT `fk-weight_min_same_client_gap_mins-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
