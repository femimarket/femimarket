ALTER TABLE IF EXISTS care.dbs MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.dbs ADD CONSTRAINT `fk-dbs-user_id` FOREIGN KEY IF NOT EXISTS `fk-dbs-user_id` (user_id) REFERENCES care.users (id);
