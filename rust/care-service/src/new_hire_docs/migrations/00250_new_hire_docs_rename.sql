BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.new_hire_docs_new
            MODIFY COLUMN candidate_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_candidate_id,
            DROP COLUMN old_user_id;
        DROP TABLE care.new_hire_docs;
        RENAME TABLE care.new_hire_docs_new TO care.new_hire_docs;
    END IF;
END;
