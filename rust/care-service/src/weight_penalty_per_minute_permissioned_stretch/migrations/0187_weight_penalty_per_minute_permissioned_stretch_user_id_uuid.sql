ALTER TABLE IF EXISTS care.weight_penalty_per_minute_permissioned_stretch MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_per_minute_permissioned_stretch ADD CONSTRAINT `fk-weight_penalty_per_minute_permissioned_stretch-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_permissioned_stretch-user_id` (user_id) REFERENCES care.users (id);
