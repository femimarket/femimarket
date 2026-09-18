BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'new_hire_docs' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.new_hire_docs_new AS child JOIN user.users_new AS parent ON child.old_candidate_id = parent.old_id SET child.candidate_id = parent.id;
        UPDATE care.new_hire_docs_new AS child JOIN user.users_new AS parent ON child.old_user_id = parent.old_id SET child.user_id = parent.id;
    END IF;
END;
