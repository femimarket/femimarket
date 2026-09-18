BEGIN NOT ATOMIC
    ALTER TABLE care.rota DROP FOREIGN KEY IF EXISTS `fk-rota-user_id`;
    ALTER TABLE care.rota ADD CONSTRAINT `fk-rota-user_id` FOREIGN KEY IF NOT EXISTS `fk-rota-user_id` (user_id) REFERENCES user.users (id);
END;
