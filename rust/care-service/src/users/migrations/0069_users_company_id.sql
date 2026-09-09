ALTER TABLE care.users ADD COLUMN IF NOT EXISTS company_id VARCHAR(255) NULL;
ALTER TABLE care.users ADD CONSTRAINT users_company_id FOREIGN KEY IF NOT EXISTS users_company_id (company_id) REFERENCES care.users (id);
