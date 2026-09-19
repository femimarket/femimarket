BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'matrix' AND TABLE_NAME = 'threads' AND COLUMN_NAME = 'id' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS matrix.threads_new;
        CREATE TABLE matrix.threads_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            post_id UUID NOT NULL UNIQUE,
            event_id VARCHAR(255) NOT NULL UNIQUE,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
        );
        INSERT INTO matrix.threads_new (post_id, event_id, created_at, updated_at) SELECT post_id, event_id, created_at, updated_at FROM matrix.threads ORDER BY id;
    END IF;
END;
