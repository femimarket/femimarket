BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'user_type' AND NOT (DATA_TYPE = 'enum' AND IS_NULLABLE = 'NO' AND COLUMN_TYPE = 'enum(''ServiceUser'',''Staff'',''Candidate'',''Management'',''Company'')')) THEN
        ALTER TABLE care.users MODIFY COLUMN user_type ENUM('ServiceUser', 'Staff', 'Candidate', 'Management', 'Company') NOT NULL;
    END IF;
END;
