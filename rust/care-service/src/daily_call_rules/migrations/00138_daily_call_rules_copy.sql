BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'daily_call_rules' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.daily_call_rules_new;
        CREATE TABLE care.daily_call_rules_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            client_id INT NOT NULL,
            max_carers INT NOT NULL,
            max_calls_per_carer INT NOT NULL,
            from_date DATE NOT NULL,
            `to_date` DATE NOT NULL,
            note VARCHAR(255) NOT NULL,
            user_id INT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY client_id (client_id),
            KEY `fk-daily_call_rules-user_id` (user_id)
        );
        INSERT INTO care.daily_call_rules_new (id, client_id, max_carers, max_calls_per_carer, from_date, `to_date`, note, created_at, old_user_id) SELECT id, client_id, max_carers, max_calls_per_carer, from_date, `to_date`, note, created_at, user_id FROM care.daily_call_rules;
    END IF;
END;
