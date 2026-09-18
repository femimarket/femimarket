BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.back_to_back_rules_new AS child JOIN care.shifts_new AS parent ON child.old_shift1_id = parent.old_id SET child.shift1_id = parent.id;
        UPDATE care.back_to_back_rules_new AS child JOIN care.shifts_new AS parent ON child.old_shift2_id = parent.old_id SET child.shift2_id = parent.id;
        UPDATE care.back_to_back_rules_new AS child JOIN user.users_new AS parent ON child.old_user_id = parent.old_id SET child.user_id = parent.id;
    END IF;
END;
