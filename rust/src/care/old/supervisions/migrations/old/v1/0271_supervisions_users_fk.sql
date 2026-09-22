BEGIN NOT ATOMIC
    ALTER TABLE care.supervisions DROP FOREIGN KEY IF EXISTS `fk-supervisions-user_id`;
    ALTER TABLE care.supervisions ADD CONSTRAINT `fk-supervisions-user_id` FOREIGN KEY IF NOT EXISTS `fk-supervisions-user_id` (user_id) REFERENCES user.users (id);
END;
