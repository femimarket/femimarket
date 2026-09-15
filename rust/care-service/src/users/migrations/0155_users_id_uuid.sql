BEGIN NOT ATOMIC
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS `users_company_id`;
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS `users_created_by`;
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS `users_updated_by`;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'uuid_v7()')) THEN
        ALTER TABLE care.users MODIFY COLUMN id UUID NOT NULL DEFAULT UUID_v7();
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'company_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.users MODIFY COLUMN company_id UUID NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'created_by' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE care.users MODIFY COLUMN created_by UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'updated_by' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE care.users MODIFY COLUMN updated_by UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'company_id') THEN
        ALTER TABLE care.users ADD CONSTRAINT `users_company_id` FOREIGN KEY IF NOT EXISTS `users_company_id` (company_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'created_by') THEN
        ALTER TABLE care.users ADD CONSTRAINT `users_created_by` FOREIGN KEY IF NOT EXISTS `users_created_by` (created_by) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'updated_by') THEN
        ALTER TABLE care.users ADD CONSTRAINT `users_updated_by` FOREIGN KEY IF NOT EXISTS `users_updated_by` (updated_by) REFERENCES care.users (id);
    END IF;
END;
