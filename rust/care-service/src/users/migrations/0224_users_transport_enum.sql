BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'transport' AND NOT (DATA_TYPE = 'enum' AND IS_NULLABLE = 'YES' AND COLUMN_TYPE = 'enum(''Public'',''Car1'',''Scooter0'',''Bike0'')')) THEN
        ALTER TABLE care.users MODIFY COLUMN transport ENUM('Public', 'Car1', 'Scooter0', 'Bike0') NULL;
    END IF;
END;
