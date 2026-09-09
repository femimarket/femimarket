ALTER TABLE IF EXISTS care.supervisions MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.supervisions ADD CONSTRAINT `fk-supervisions-user_id` FOREIGN KEY IF NOT EXISTS `fk-supervisions-user_id` (user_id) REFERENCES care.users (id);
