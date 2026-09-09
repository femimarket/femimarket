ALTER TABLE IF EXISTS care.gender_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.gender_rules ADD CONSTRAINT `fk-gender_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-gender_rules-user_id` (user_id) REFERENCES care.users (id);
