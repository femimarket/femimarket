ALTER TABLE IF EXISTS care.dbs_update MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.dbs_update ADD CONSTRAINT `fk-dbs_update-user_id` FOREIGN KEY IF NOT EXISTS `fk-dbs_update-user_id` (user_id) REFERENCES care.users (id);
