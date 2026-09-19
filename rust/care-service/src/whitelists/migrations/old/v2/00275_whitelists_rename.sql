BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.whitelists_new
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            MODIFY COLUMN staff_id INT NOT NULL,
            MODIFY COLUMN shift_id INT NOT NULL,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            DROP COLUMN old_staff_id,
            DROP COLUMN old_shift_id,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.whitelists;
        RENAME TABLE care.whitelists_new TO care.whitelists;
    END IF;
END;
