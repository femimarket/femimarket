BEGIN NOT ATOMIC
    DECLARE first_user_id UUID;
    SET first_user_id = (SELECT id FROM care.users ORDER BY created_at LIMIT 1);
    EXECUTE IMMEDIATE CONCAT('ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS parent_id UUID NOT NULL DEFAULT ''', first_user_id, '''');
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-parent_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-parent_id` (parent_id) REFERENCES care.users (id);
END;
