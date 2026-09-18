BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'max_early_leave_min' AND IS_NULLABLE = 'YES') THEN
        ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS max_early_leave_min_new INT NOT NULL DEFAULT 0;
        UPDATE care.shifts SET max_early_leave_min_new = IFNULL(max_early_leave_min, 0);
        ALTER TABLE care.shifts DROP COLUMN IF EXISTS max_early_leave_min;
        ALTER TABLE care.shifts CHANGE COLUMN IF EXISTS max_early_leave_min_new max_early_leave_min INT NOT NULL DEFAULT 0;
    END IF;
END;
