BEGIN NOT ATOMIC
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS parent_id UUID NULL;
    UPDATE care.shifts SET parent_id = (SELECT id FROM care.users ORDER BY created_at LIMIT 1) WHERE parent_id IS NULL;
    ALTER TABLE care.shifts MODIFY COLUMN parent_id UUID NOT NULL;
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-parent_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-parent_id` (parent_id) REFERENCES care.users (id);
END;
