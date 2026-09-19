BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'earliest_start' AND NOT (DATA_TYPE = 'time' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN earliest_start TIME NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'latest_start' AND NOT (DATA_TYPE = 'time' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN latest_start TIME NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'duration_mins' AND NOT (DATA_TYPE = 'int' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN duration_mins INT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'max_late_mins' AND NOT (DATA_TYPE = 'int' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN max_late_mins INT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'staff1_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN staff1_id UUID NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'staffs_required' AND NOT (DATA_TYPE = 'int' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN staffs_required INT NOT NULL;
    END IF;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS status ENUM('Draft', 'Active', 'Cancelled') NOT NULL DEFAULT 'Draft';
END;
