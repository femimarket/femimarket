ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS staffs_early_leave_count INT NOT NULL DEFAULT 0;
