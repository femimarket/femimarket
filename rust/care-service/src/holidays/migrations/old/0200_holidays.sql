BEGIN NOT ATOMIC
    CREATE TABLE IF NOT EXISTS care.holidays (
        id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
        staff_id INT NOT NULL,
        from_date DATE NOT NULL,
        `to_date` DATE NOT NULL,
        start_time TIME NOT NULL,
        end_time TIME NOT NULL,
        note VARCHAR(255) NOT NULL,
        user_id UUID NOT NULL,
        created_at TIMESTAMP NOT NULL,
        updated_note VARCHAR(255) NULL,
        updated_at TIMESTAMP NULL,
        approved_note VARCHAR(255) NULL,
        approved TIMESTAMP NULL,
        CONSTRAINT `fk-holidays-staff_id` FOREIGN KEY (staff_id) REFERENCES care.staffs (id),
        CONSTRAINT `fk-holidays-user_id` FOREIGN KEY (user_id) REFERENCES care.users (id)
    );
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND COLUMN_NAME = 'id') = 'int' THEN
        INSERT INTO care.holidays (id, staff_id, from_date, `to_date`, start_time, end_time, note, user_id, created_at, updated_note, updated_at, approved_note, approved)
        SELECT id, staff_id, from_date, `to_date`, start_time, end_time, note, user_id, created_at, updated_note, updated_at, approved_note, approved
        FROM care.availabilities AS a
        WHERE NOT EXISTS (SELECT 1 FROM care.holidays AS h WHERE h.id = a.id);
    END IF;
END;
