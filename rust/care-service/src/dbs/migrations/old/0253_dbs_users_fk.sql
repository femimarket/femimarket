BEGIN NOT ATOMIC
    ALTER TABLE care.dbs DROP FOREIGN KEY IF EXISTS `fk-dbs-user_id`;
    ALTER TABLE care.dbs ADD CONSTRAINT `fk-dbs-user_id` FOREIGN KEY IF NOT EXISTS `fk-dbs-user_id` (user_id) REFERENCES user.users (id);
END;
