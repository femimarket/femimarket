ALTER TABLE IF EXISTS care.public_postcodes MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.public_postcodes ADD CONSTRAINT `fk-public_postcodes-user_id` FOREIGN KEY IF NOT EXISTS `fk-public_postcodes-user_id` (user_id) REFERENCES care.users (id);
