BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'public_postcodes' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.public_postcodes_new;
        CREATE TABLE care.public_postcodes_new (
            postcode_id VARCHAR(255) NOT NULL PRIMARY KEY,
            public_postcode_id VARCHAR(255) NOT NULL UNIQUE,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-public_postcodes-user_id` (user_id)
        );
        INSERT INTO care.public_postcodes_new (postcode_id, public_postcode_id, note, created_at, old_user_id) SELECT postcode_id, public_postcode_id, note, created_at, user_id FROM care.public_postcodes;
    END IF;
END;
