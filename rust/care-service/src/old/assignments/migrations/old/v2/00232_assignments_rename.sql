BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'assignments' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.assignments_new
            MODIFY COLUMN shift_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            ADD PRIMARY KEY (rota_id, shift_id, staff_id),
            DROP COLUMN old_shift_id,
            DROP COLUMN old_user_id;
        DROP TABLE care.assignments;
        RENAME TABLE care.assignments_new TO care.assignments;
    END IF;
END;
