ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-user_id` (user_id) REFERENCES care.users (id);
