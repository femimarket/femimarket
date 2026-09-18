BEGIN NOT ATOMIC
    ALTER TABLE care.dbs_update DROP FOREIGN KEY IF EXISTS `fk-dbs_update-user_id`;
    ALTER TABLE care.dbs_update ADD CONSTRAINT `fk-dbs_update-user_id` FOREIGN KEY IF NOT EXISTS `fk-dbs_update-user_id` (user_id) REFERENCES user.users (id);
END;
