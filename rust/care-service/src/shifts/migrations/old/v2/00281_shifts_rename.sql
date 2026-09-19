BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.shifts_new
            MODIFY COLUMN service_user_id INT NOT NULL,
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            MODIFY COLUMN parent_id INT NOT NULL,
            DROP COLUMN old_id,
            DROP COLUMN old_service_user_id,
            DROP COLUMN old_staff1_id,
            DROP COLUMN old_staff2_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            DROP COLUMN old_parent_id,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.shifts;
        RENAME TABLE care.shifts_new TO care.shifts;
    END IF;
END;
