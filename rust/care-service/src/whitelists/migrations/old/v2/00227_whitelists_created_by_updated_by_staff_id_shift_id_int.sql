BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.whitelists_new AS child JOIN user.users_new AS parent ON child.old_created_by = parent.old_id SET child.created_by = parent.id;
        UPDATE care.whitelists_new AS child JOIN user.users_new AS parent ON child.old_updated_by = parent.old_id SET child.updated_by = parent.id;
        UPDATE care.whitelists_new AS child JOIN user.users_new AS parent ON child.old_staff_id = parent.old_id SET child.staff_id = parent.id;
        UPDATE care.whitelists_new AS child JOIN care.shifts_new AS parent ON child.old_shift_id = parent.old_id SET child.shift_id = parent.id;
    END IF;
END;
