BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_partial_double_up DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_partial_double_up-user_id`;
    ALTER TABLE care.weight_penalty_partial_double_up ADD CONSTRAINT `fk-weight_penalty_partial_double_up-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_partial_double_up-user_id` (user_id) REFERENCES user.users (id);
END;
