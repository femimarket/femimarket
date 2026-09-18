BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_min_same_client_gap_mins' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weight_min_same_client_gap_mins_new;
        CREATE TABLE care.weight_min_same_client_gap_mins_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            mins INT NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-weight_min_same_client_gap_mins-user_id` (user_id)
        );
        INSERT INTO care.weight_min_same_client_gap_mins_new (id, mins, note, created_at, old_user_id) SELECT id, mins, note, created_at, user_id FROM care.weight_min_same_client_gap_mins;
    END IF;
END;
