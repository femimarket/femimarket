ALTER TABLE IF EXISTS care.packages MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.packages ADD CONSTRAINT `fk-packages-user_id` FOREIGN KEY IF NOT EXISTS `fk-packages-user_id` (user_id) REFERENCES care.users (id);
