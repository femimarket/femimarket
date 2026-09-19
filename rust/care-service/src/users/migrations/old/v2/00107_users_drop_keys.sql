BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_company_id, DROP FOREIGN KEY IF EXISTS users_created_by, DROP FOREIGN KEY IF EXISTS users_updated_by;
    END IF;
END;
