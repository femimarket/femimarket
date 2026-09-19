BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.whitelists_new;
        CREATE TABLE care.whitelists_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            staff_id INT NULL,
            shift_id INT NULL,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            old_staff_id UUID NULL,
            old_shift_id UUID NULL,
            KEY `fk-whitelists-created_by` (created_by),
            KEY `fk-whitelists-shift_id` (shift_id),
            KEY `fk-whitelists-updated_by` (updated_by),
            UNIQUE KEY `uq-whitelists-staff_id-shift_id` (staff_id, shift_id)
        );
        INSERT INTO care.whitelists_new (id, created_at, updated_at, reason, old_created_by, old_updated_by, old_staff_id, old_shift_id) SELECT id, created_at, updated_at, reason, created_by, updated_by, staff_id, shift_id FROM care.whitelists;
    END IF;
END;
