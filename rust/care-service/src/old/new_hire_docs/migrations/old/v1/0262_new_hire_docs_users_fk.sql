BEGIN NOT ATOMIC
    ALTER TABLE care.new_hire_docs DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-candidate_id`;
    ALTER TABLE care.new_hire_docs DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-user_id`;
    ALTER TABLE care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-candidate_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-candidate_id` (candidate_id) REFERENCES user.users (id);
    ALTER TABLE care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-user_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-user_id` (user_id) REFERENCES user.users (id);
END;
