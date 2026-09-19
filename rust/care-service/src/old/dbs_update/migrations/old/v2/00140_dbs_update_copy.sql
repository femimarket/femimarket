BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'dbs_update' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.dbs_update_new;
        CREATE TABLE care.dbs_update_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            dbs_id INT NOT NULL,
            status VARCHAR(255) NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY dbs_id (dbs_id),
            KEY `fk-dbs_update-user_id` (user_id)
        );
        INSERT INTO care.dbs_update_new (id, dbs_id, status, note, created_at, old_user_id) SELECT id, dbs_id, status, note, created_at, user_id FROM care.dbs_update;
    END IF;
END;
