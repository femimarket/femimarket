BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'time_rules' AND COLUMN_NAME = 'call_type' AND NOT (DATA_TYPE = 'enum' AND IS_NULLABLE = 'NO' AND COLUMN_TYPE = 'enum(''breakfast30'',''breakfast45'',''breakfast60'',''lunch30'',''lunch45'',''lunch60'',''tea30'',''tea45'',''tea60'',''bedtime30'',''bedtime45'',''bedtime60'',''long_hours'',''waking_night'',''live_in'')')) THEN
        ALTER TABLE care.time_rules MODIFY COLUMN call_type ENUM('breakfast30', 'breakfast45', 'breakfast60', 'lunch30', 'lunch45', 'lunch60', 'tea30', 'tea45', 'tea60', 'bedtime30', 'bedtime45', 'bedtime60', 'long_hours', 'waking_night', 'live_in') NOT NULL;
    END IF;
END;
