ALTER TABLE IF EXISTS care.rota MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.rota ADD CONSTRAINT `fk-rota-user_id` FOREIGN KEY IF NOT EXISTS `fk-rota-user_id` (user_id) REFERENCES care.users (id);
