ALTER TABLE IF EXISTS care.preferences MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.preferences ADD CONSTRAINT `fk-preferences-user_id` FOREIGN KEY IF NOT EXISTS `fk-preferences-user_id` (user_id) REFERENCES care.users (id);
