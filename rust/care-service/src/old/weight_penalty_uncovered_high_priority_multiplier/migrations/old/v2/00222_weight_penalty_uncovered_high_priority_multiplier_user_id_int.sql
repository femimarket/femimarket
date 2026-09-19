BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_uncovered_high_priority_multiplier' AND DATA_TYPE = 'uuid') THEN
        UPDATE care.weight_penalty_uncovered_high_priority_multiplier_new AS child JOIN user.users_new AS parent ON child.old_user_id = parent.old_id SET child.user_id = parent.id;
    END IF;
END;
