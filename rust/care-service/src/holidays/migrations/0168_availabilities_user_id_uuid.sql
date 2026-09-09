ALTER TABLE IF EXISTS care.availabilities MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.availabilities ADD CONSTRAINT `fk-availabilities-user_id` FOREIGN KEY IF NOT EXISTS `fk-availabilities-user_id` (user_id) REFERENCES care.users (id);
