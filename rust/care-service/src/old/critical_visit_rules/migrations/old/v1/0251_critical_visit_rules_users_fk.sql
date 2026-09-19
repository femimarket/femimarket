BEGIN NOT ATOMIC
    ALTER TABLE care.critical_visit_rules DROP FOREIGN KEY IF EXISTS `fk-critical_visit_rules-user_id`;
    ALTER TABLE care.critical_visit_rules ADD CONSTRAINT `fk-critical_visit_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-critical_visit_rules-user_id` (user_id) REFERENCES user.users (id);
END;
