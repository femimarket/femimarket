BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND COLUMN_NAME = 'candidate_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.new_hire_docs MODIFY COLUMN candidate_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND COLUMN_NAME = 'candidate_id') THEN
        ALTER TABLE IF EXISTS care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-candidate_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-candidate_id` (candidate_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.new_hire_docs MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.new_hire_docs ADD CONSTRAINT `fk-new_hire_docs-user_id` FOREIGN KEY IF NOT EXISTS `fk-new_hire_docs-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
