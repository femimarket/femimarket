BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'rota' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.rota_new;
        CREATE TABLE care.rota_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            wall_seconds DOUBLE NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-rota-user_id` (user_id)
        );
        INSERT INTO care.rota_new (id, from_date, `to_date`, wall_seconds, note, created_at, old_user_id) SELECT id, from_date, `to_date`, wall_seconds, note, created_at, user_id FROM care.rota;
    END IF;
END;
