BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_non_preferred_worker DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_non_preferred_worker-user_id`;
    ALTER TABLE care.weight_penalty_non_preferred_worker ADD CONSTRAINT `fk-weight_penalty_non_preferred_worker-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_non_preferred_worker-user_id` (user_id) REFERENCES user.users (id);
END;
