ALTER TABLE IF EXISTS care.passenger_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.passenger_rules ADD CONSTRAINT `fk-passenger_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-passenger_rules-user_id` (user_id) REFERENCES care.users (id);
