BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'dbs' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.dbs_new;
        CREATE TABLE care.dbs_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            user_id INT NULL,
            certificate_number VARCHAR(255) NULL,
            update_service BOOLEAN NOT NULL,
            ref VARCHAR(255) NULL,
            ref_time TIMESTAMP NULL,
            paid_note VARCHAR(255) NULL,
            paid_at TIMESTAMP NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-dbs-user_id` (user_id)
        );
        INSERT INTO care.dbs_new (id, certificate_number, update_service, ref, ref_time, paid_note, paid_at, created_at, old_user_id) SELECT id, certificate_number, update_service, ref, ref_time, paid_note, paid_at, created_at, user_id FROM care.dbs;
    END IF;
END;
