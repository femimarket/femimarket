BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE care.holidays MODIFY COLUMN id VARCHAR(36) NOT NULL;
        ALTER TABLE care.holidays MODIFY COLUMN id UUID NOT NULL DEFAULT UUID_v7();
    END IF;
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'staff_id') = 'int' THEN
        ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-staff_id`;
        ALTER TABLE care.holidays DROP COLUMN IF EXISTS staff_id;
    END IF;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS staff_id UUID NOT NULL;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS from_at DATETIME NULL;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS to_at DATETIME NULL;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS reason VARCHAR(255) NOT NULL;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS created_by UUID NOT NULL;
    ALTER TABLE care.holidays ADD COLUMN IF NOT EXISTS updated_by UUID NOT NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'created_at' AND NOT (DATA_TYPE = 'timestamp' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'current_timestamp()')) THEN
        ALTER TABLE care.holidays MODIFY COLUMN created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'updated_at' AND NOT (DATA_TYPE = 'timestamp' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'current_timestamp()' AND EXTRA = 'on update current_timestamp()')) THEN
        ALTER TABLE care.holidays MODIFY COLUMN updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'staff_id') THEN
        ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-staff_id` FOREIGN KEY IF NOT EXISTS `fk-holidays-staff_id` (staff_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'created_by') THEN
        ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-created_by` FOREIGN KEY IF NOT EXISTS `fk-holidays-created_by` (created_by) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'updated_by') THEN
        ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-updated_by` FOREIGN KEY IF NOT EXISTS `fk-holidays-updated_by` (updated_by) REFERENCES care.users (id);
    END IF;
    ALTER TABLE care.holidays ADD UNIQUE KEY IF NOT EXISTS `uq-holidays-staff_id` (staff_id);
    ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-user_id`;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS from_date;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS `to_date`;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS start_time;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS end_time;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS note;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS user_id;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS updated_note;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS approved_note;
    ALTER TABLE care.holidays DROP COLUMN IF EXISTS approved;
END;
