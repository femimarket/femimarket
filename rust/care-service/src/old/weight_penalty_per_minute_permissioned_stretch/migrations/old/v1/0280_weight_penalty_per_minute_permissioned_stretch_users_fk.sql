BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_per_minute_permissioned_stretch DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_per_minute_permissioned_stretch-user_id`;
    ALTER TABLE care.weight_penalty_per_minute_permissioned_stretch ADD CONSTRAINT `fk-weight_penalty_per_minute_permissioned_stretch-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_permissioned_stretch-user_id` (user_id) REFERENCES user.users (id);
END;
