BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE user.users DROP FOREIGN KEY IF EXISTS users_company_id, DROP FOREIGN KEY IF EXISTS users_created_by, DROP FOREIGN KEY IF EXISTS users_updated_by;
    END IF;
END;
