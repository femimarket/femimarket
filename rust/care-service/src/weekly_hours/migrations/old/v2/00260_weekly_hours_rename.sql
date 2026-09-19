BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weekly_hours' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weekly_hours_new
            DROP COLUMN old_user_id;
        DROP TABLE care.weekly_hours;
        RENAME TABLE care.weekly_hours_new TO care.weekly_hours;
    END IF;
END;
