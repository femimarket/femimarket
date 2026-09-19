BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'shift_type' AND COLUMN_TYPE = 'enum(''breakfast30'',''breakfast45'',''breakfast60'',''lunch30'',''lunch45'',''lunch60'',''tea30'',''tea45'',''tea60'',''bedtime30'',''bedtime45'',''bedtime60'',''long_hours'',''waking_night'',''live_in'')') THEN
        ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS shift_type_new ENUM('Breakfast30', 'Breakfast45', 'Breakfast60', 'Lunch30', 'Lunch45', 'Lunch60', 'Tea30', 'Tea45', 'Tea60', 'Bedtime30', 'Bedtime45', 'Bedtime60', 'LongHours', 'WakingNight', 'LiveIn') NULL;
        UPDATE care.shifts SET shift_type_new = CASE shift_type
            WHEN 'breakfast30' THEN 'Breakfast30'
            WHEN 'breakfast45' THEN 'Breakfast45'
            WHEN 'breakfast60' THEN 'Breakfast60'
            WHEN 'lunch30' THEN 'Lunch30'
            WHEN 'lunch45' THEN 'Lunch45'
            WHEN 'lunch60' THEN 'Lunch60'
            WHEN 'tea30' THEN 'Tea30'
            WHEN 'tea45' THEN 'Tea45'
            WHEN 'tea60' THEN 'Tea60'
            WHEN 'bedtime30' THEN 'Bedtime30'
            WHEN 'bedtime45' THEN 'Bedtime45'
            WHEN 'bedtime60' THEN 'Bedtime60'
            WHEN 'long_hours' THEN 'LongHours'
            WHEN 'waking_night' THEN 'WakingNight'
            WHEN 'live_in' THEN 'LiveIn'
        END;
        ALTER TABLE care.shifts DROP COLUMN IF EXISTS shift_type;
        ALTER TABLE care.shifts CHANGE COLUMN IF EXISTS shift_type_new shift_type ENUM('Breakfast30', 'Breakfast45', 'Breakfast60', 'Lunch30', 'Lunch45', 'Lunch60', 'Tea30', 'Tea45', 'Tea60', 'Bedtime30', 'Bedtime45', 'Bedtime60', 'LongHours', 'WakingNight', 'LiveIn') NULL;
    END IF;
END;
