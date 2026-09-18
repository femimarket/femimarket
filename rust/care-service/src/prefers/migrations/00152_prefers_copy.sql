BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'prefers' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.prefers_new;
        CREATE TABLE care.prefers_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff_id INT NULL,
            shift_id INT NULL,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            old_staff_id UUID NULL,
            old_shift_id UUID NULL,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            KEY `fk-prefers-created_by` (created_by),
            KEY `fk-prefers-shift_id` (shift_id),
            KEY `fk-prefers-staff_id` (staff_id),
            KEY `fk-prefers-updated_by` (updated_by)
        );
        INSERT INTO care.prefers_new (reason, created_at, updated_at, old_staff_id, old_shift_id, old_created_by, old_updated_by) SELECT reason, created_at, updated_at, staff_id, shift_id, created_by, updated_by FROM care.prefers ORDER BY id;
    END IF;
END;
