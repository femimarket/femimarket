BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'matrix' AND TABLE_NAME = 'threads' AND COLUMN_NAME = 'id' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE matrix.threads;
        RENAME TABLE matrix.threads_new TO matrix.threads;
    END IF;
END;
