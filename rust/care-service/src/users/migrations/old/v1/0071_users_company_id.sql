BEGIN NOT ATOMIC
    ALTER TABLE care.users ADD COLUMN IF NOT EXISTS company_id VARCHAR(255) NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'company_id') THEN
        ALTER TABLE care.users ADD CONSTRAINT users_company_id FOREIGN KEY IF NOT EXISTS users_company_id (company_id) REFERENCES care.users (id);
    END IF;
END;
