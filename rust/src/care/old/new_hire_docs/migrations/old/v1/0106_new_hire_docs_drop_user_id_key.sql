ALTER TABLE IF EXISTS care.new_hire_docs DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-candidate_id`;
ALTER TABLE IF EXISTS care.new_hire_docs DROP FOREIGN KEY IF EXISTS `new_hire_docs_ibfk_1`;
ALTER TABLE IF EXISTS care.new_hire_docs DROP FOREIGN KEY IF EXISTS `fk-new_hire_docs-user_id`;
ALTER TABLE IF EXISTS care.new_hire_docs DROP FOREIGN KEY IF EXISTS `new_hire_docs_ibfk_2`;
