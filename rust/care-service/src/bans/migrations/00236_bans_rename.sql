BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'bans' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.bans_new
            MODIFY COLUMN staff1_id INT NOT NULL,
            MODIFY COLUMN staff2_id INT NOT NULL,
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_staff1_id,
            DROP COLUMN old_staff2_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.bans;
        RENAME TABLE care.bans_new TO care.bans;
    END IF;
END;
