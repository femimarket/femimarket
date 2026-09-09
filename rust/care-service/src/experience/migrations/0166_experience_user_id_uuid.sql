ALTER TABLE IF EXISTS care.experience MODIFY COLUMN user_id UUID NULL;
ALTER TABLE IF EXISTS care.experience ADD CONSTRAINT `fk-experience-user_id` FOREIGN KEY IF NOT EXISTS `fk-experience-user_id` (user_id) REFERENCES care.users (id);
