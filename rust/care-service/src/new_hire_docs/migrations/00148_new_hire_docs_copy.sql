BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.new_hire_docs_new;
        CREATE TABLE care.new_hire_docs_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            candidate_id INT NULL,
            kind VARCHAR(255) NOT NULL,
            file VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_candidate_id UUID NULL,
            old_user_id UUID NULL,
            KEY `fk-new_hire_docs-candidate_id` (candidate_id),
            KEY `fk-new_hire_docs-user_id` (user_id)
        );
        INSERT INTO care.new_hire_docs_new (id, kind, file, created_at, old_candidate_id, old_user_id) SELECT id, kind, file, created_at, candidate_id, user_id FROM care.new_hire_docs;
    END IF;
END;
