BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'rota' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.rota_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.rota;
        RENAME TABLE care.rota_new TO care.rota;
    END IF;
END;
