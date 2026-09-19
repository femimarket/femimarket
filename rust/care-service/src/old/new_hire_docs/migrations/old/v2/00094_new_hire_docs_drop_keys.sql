BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.new_hire_docs DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-candidate_id`, DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-user_id`;
    END IF;
END;
