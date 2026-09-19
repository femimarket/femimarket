BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'prefers' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.prefers_new
            MODIFY COLUMN staff_id INT NOT NULL,
            MODIFY COLUMN shift_id INT NOT NULL,
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_staff_id,
            DROP COLUMN old_shift_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.prefers;
        RENAME TABLE care.prefers_new TO care.prefers;
    END IF;
END;
