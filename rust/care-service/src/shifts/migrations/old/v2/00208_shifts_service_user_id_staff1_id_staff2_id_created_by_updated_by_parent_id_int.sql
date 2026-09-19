BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_service_user_id = parent.old_id SET child.service_user_id = parent.id;
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_staff1_id = parent.old_id SET child.staff1_id = parent.id;
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_staff2_id = parent.old_id SET child.staff2_id = parent.id;
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_created_by = parent.old_id SET child.created_by = parent.id;
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_updated_by = parent.old_id SET child.updated_by = parent.id;
        UPDATE care.shifts_new AS child JOIN user.users_new AS parent ON child.old_parent_id = parent.old_id SET child.parent_id = parent.id;
    END IF;
END;
