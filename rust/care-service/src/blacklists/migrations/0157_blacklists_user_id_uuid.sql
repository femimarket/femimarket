ALTER TABLE IF EXISTS care.blacklists MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.blacklists ADD CONSTRAINT `fk-blacklists-user_id` FOREIGN KEY IF NOT EXISTS `fk-blacklists-user_id` (user_id) REFERENCES care.users (id);
