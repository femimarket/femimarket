BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'status' AND COLUMN_TYPE = 'enum(''Draft'',''Active'',''Cancelled'')') THEN
        ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS status_new ENUM('Blueprint', 'Proposed', 'Active', 'Cancelled') NOT NULL DEFAULT 'Blueprint';
        UPDATE care.shifts SET status_new = CASE status WHEN 'Draft' THEN 'Blueprint' ELSE status END;
        ALTER TABLE care.shifts DROP COLUMN IF EXISTS status;
        ALTER TABLE care.shifts CHANGE COLUMN IF EXISTS status_new status ENUM('Blueprint', 'Proposed', 'Active', 'Cancelled') NOT NULL DEFAULT 'Blueprint';
    END IF;
END;
