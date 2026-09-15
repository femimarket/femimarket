BEGIN NOT ATOMIC
    ALTER TABLE care.weight_min_same_client_gap_mins DROP FOREIGN KEY IF EXISTS `fk-weight_min_same_client_gap_mins-user_id`;
    ALTER TABLE care.weight_min_same_client_gap_mins ADD CONSTRAINT `fk-weight_min_same_client_gap_mins-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_min_same_client_gap_mins-user_id` (user_id) REFERENCES user.users (id);
END;
