ALTER TABLE care.shifts MODIFY COLUMN earliest_start TIME NULL;
ALTER TABLE care.shifts MODIFY COLUMN latest_start TIME NULL;
ALTER TABLE care.shifts MODIFY COLUMN duration_mins INT NULL;
ALTER TABLE care.shifts MODIFY COLUMN max_late_mins INT NULL;
ALTER TABLE care.shifts MODIFY COLUMN staff1_id UUID NULL;
ALTER TABLE care.shifts MODIFY COLUMN staffs_required INT NOT NULL;
ALTER TABLE care.shifts MODIFY COLUMN status ENUM('Draft', 'Active', 'Cancelled') NOT NULL DEFAULT 'Draft';
