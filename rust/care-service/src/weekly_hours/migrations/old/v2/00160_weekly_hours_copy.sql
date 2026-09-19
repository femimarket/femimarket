BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weekly_hours' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.weekly_hours_new;
        CREATE TABLE care.weekly_hours_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            user_id INT NULL,
            monday_morning BOOLEAN NOT NULL,
            monday_lunch BOOLEAN NOT NULL,
            monday_tea BOOLEAN NOT NULL,
            monday_evening BOOLEAN NOT NULL,
            monday_night BOOLEAN NOT NULL,
            tuesday_morning BOOLEAN NOT NULL,
            tuesday_lunch BOOLEAN NOT NULL,
            tuesday_tea BOOLEAN NOT NULL,
            tuesday_evening BOOLEAN NOT NULL,
            tuesday_night BOOLEAN NOT NULL,
            wednesday_morning BOOLEAN NOT NULL,
            wednesday_lunch BOOLEAN NOT NULL,
            wednesday_tea BOOLEAN NOT NULL,
            wednesday_evening BOOLEAN NOT NULL,
            wednesday_night BOOLEAN NOT NULL,
            thursday_morning BOOLEAN NOT NULL,
            thursday_lunch BOOLEAN NOT NULL,
            thursday_tea BOOLEAN NOT NULL,
            thursday_evening BOOLEAN NOT NULL,
            thursday_night BOOLEAN NOT NULL,
            friday_morning BOOLEAN NOT NULL,
            friday_lunch BOOLEAN NOT NULL,
            friday_tea BOOLEAN NOT NULL,
            friday_evening BOOLEAN NOT NULL,
            friday_night BOOLEAN NOT NULL,
            saturday_morning BOOLEAN NOT NULL,
            saturday_lunch BOOLEAN NOT NULL,
            saturday_tea BOOLEAN NOT NULL,
            saturday_evening BOOLEAN NOT NULL,
            saturday_night BOOLEAN NOT NULL,
            sunday_morning BOOLEAN NOT NULL,
            sunday_lunch BOOLEAN NOT NULL,
            sunday_tea BOOLEAN NOT NULL,
            sunday_evening BOOLEAN NOT NULL,
            sunday_night BOOLEAN NOT NULL,
            note VARCHAR(255) NOT NULL,
            created_at TIMESTAMP NOT NULL,
            old_user_id UUID NULL,
            KEY `fk-weekly_hours-user_id` (user_id)
        );
        INSERT INTO care.weekly_hours_new (id, monday_morning, monday_lunch, monday_tea, monday_evening, monday_night, tuesday_morning, tuesday_lunch, tuesday_tea, tuesday_evening, tuesday_night, wednesday_morning, wednesday_lunch, wednesday_tea, wednesday_evening, wednesday_night, thursday_morning, thursday_lunch, thursday_tea, thursday_evening, thursday_night, friday_morning, friday_lunch, friday_tea, friday_evening, friday_night, saturday_morning, saturday_lunch, saturday_tea, saturday_evening, saturday_night, sunday_morning, sunday_lunch, sunday_tea, sunday_evening, sunday_night, note, created_at, old_user_id) SELECT id, monday_morning, monday_lunch, monday_tea, monday_evening, monday_night, tuesday_morning, tuesday_lunch, tuesday_tea, tuesday_evening, tuesday_night, wednesday_morning, wednesday_lunch, wednesday_tea, wednesday_evening, wednesday_night, thursday_morning, thursday_lunch, thursday_tea, thursday_evening, thursday_night, friday_morning, friday_lunch, friday_tea, friday_evening, friday_night, saturday_morning, saturday_lunch, saturday_tea, saturday_evening, saturday_night, sunday_morning, sunday_lunch, sunday_tea, sunday_evening, sunday_night, note, created_at, user_id FROM care.weekly_hours;
    END IF;
END;
