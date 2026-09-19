BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        UPDATE user.users_new AS child JOIN user.users_new AS parent ON child.old_created_by = parent.old_id SET child.created_by = parent.id;
        UPDATE user.users_new AS child JOIN user.users_new AS parent ON child.old_updated_by = parent.old_id SET child.updated_by = parent.id;
        UPDATE user.users_new AS child JOIN user.users_new AS parent ON child.old_company_id = parent.old_id SET child.company_id = parent.id;
    END IF;
END;
