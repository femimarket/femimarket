BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'early_leave_rules' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.early_leave_rules_new AS child JOIN care.shifts_new AS parent ON child.old_shift_id = parent.old_id SET child.shift_id = parent.id;
        UPDATE care.early_leave_rules_new AS child JOIN user.users_new AS parent ON child.old_user_id = parent.old_id SET child.user_id = parent.id;
    END IF;
END;
