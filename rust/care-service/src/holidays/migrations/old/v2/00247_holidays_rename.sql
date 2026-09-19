BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.holidays_new
            MODIFY COLUMN staff_id INT NOT NULL,
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_staff_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by;
        DROP TABLE care.holidays;
        RENAME TABLE care.holidays_new TO care.holidays;
    END IF;
END;
