BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weights' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weights_new
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.weights;
        RENAME TABLE care.weights_new TO care.weights;
    END IF;
END;
