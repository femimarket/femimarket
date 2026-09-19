BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'bans' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.bans_new;
        CREATE TABLE care.bans_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            staff1_id INT NULL,
            staff2_id INT NULL,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            old_staff1_id UUID NULL,
            old_staff2_id UUID NULL,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            KEY `fk-bans-created_by` (created_by),
            KEY `fk-bans-staff1_id` (staff1_id),
            KEY `fk-bans-staff2_id` (staff2_id),
            KEY `fk-bans-updated_by` (updated_by)
        );
        INSERT INTO care.bans_new (reason, created_at, updated_at, old_staff1_id, old_staff2_id, old_created_by, old_updated_by) SELECT reason, created_at, updated_at, staff1_id, staff2_id, created_by, updated_by FROM care.bans ORDER BY id;
    END IF;
END;
