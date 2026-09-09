ALTER TABLE IF EXISTS care.new_hire_docs MODIFY COLUMN candidate_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-candidate_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-candidate_id` (candidate_id) REFERENCES care.users (id);
ALTER TABLE IF EXISTS care.new_hire_docs MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-user_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-user_id` (user_id) REFERENCES care.users (id);
