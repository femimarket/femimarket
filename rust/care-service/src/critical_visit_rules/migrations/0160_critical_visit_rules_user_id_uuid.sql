ALTER TABLE IF EXISTS care.critical_visit_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.critical_visit_rules ADD CONSTRAINT `fk-critical_visit_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-critical_visit_rules-user_id` (user_id) REFERENCES care.users (id);
