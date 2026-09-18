ALTER TABLE care.new_hire_docs
    ADD CONSTRAINT `fk-new_hire_docs-candidate_id` FOREIGN KEY IF NOT EXISTS (candidate_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-new_hire_docs-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
