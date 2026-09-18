BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'status' AND COLUMN_TYPE = 'enum(''Blueprint'',''Proposed'',''Active'',''Cancelled'')') THEN
        ALTER TABLE care.shifts MODIFY COLUMN status ENUM('Draft', 'Blueprint', 'Proposed', 'Active', 'Cancelled') NOT NULL DEFAULT 'Draft';
    END IF;
END;
