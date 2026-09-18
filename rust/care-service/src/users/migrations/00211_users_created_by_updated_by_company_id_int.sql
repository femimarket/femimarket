BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.users_new AS child JOIN care.users_new AS parent ON child.old_created_by = parent.old_id SET child.created_by = parent.id;
        UPDATE care.users_new AS child JOIN care.users_new AS parent ON child.old_updated_by = parent.old_id SET child.updated_by = parent.id;
        UPDATE care.users_new AS child JOIN care.users_new AS parent ON child.old_company_id = parent.old_id SET child.company_id = parent.id;
    END IF;
END;
