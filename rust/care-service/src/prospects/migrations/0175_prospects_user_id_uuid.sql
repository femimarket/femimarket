ALTER TABLE IF EXISTS care.prospects MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.prospects ADD CONSTRAINT `fk-prospects-user_id` FOREIGN KEY IF NOT EXISTS `fk-prospects-user_id` (user_id) REFERENCES care.users (id);
