BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'holidays' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.holidays_new;
        CREATE TABLE care.holidays_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            staff_id INT NULL,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            availability ENUM('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight') NOT NULL,
            is_on BOOLEAN NOT NULL DEFAULT 0,
            old_staff_id UUID NULL,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            KEY `fk-holidays-created_by` (created_by),
            KEY `fk-holidays-updated_by` (updated_by),
            UNIQUE KEY `uq-holidays-staff_id` (staff_id, availability),
            UNIQUE KEY `uq-holidays-staff_id-availability` (staff_id, availability)
        );
        INSERT INTO care.holidays_new (created_at, updated_at, reason, availability, is_on, old_staff_id, old_created_by, old_updated_by) SELECT created_at, updated_at, reason, availability, is_on, staff_id, created_by, updated_by FROM care.holidays ORDER BY id;
    END IF;
END;
