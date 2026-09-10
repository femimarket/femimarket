BEGIN NOT ATOMIC
    IF NOT EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'staff_id') THEN
        ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS carer_id UUID NOT NULL;
        ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS service_user_id UUID NOT NULL;
        ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS availability ENUM('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight') NOT NULL;
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-carer_id` FOREIGN KEY IF NOT EXISTS `fk-whitelists-carer_id` (carer_id) REFERENCES care.users (id);
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-service_user_id` FOREIGN KEY IF NOT EXISTS `fk-whitelists-service_user_id` (service_user_id) REFERENCES care.users (id);
    END IF;
    ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS reason VARCHAR(255) NOT NULL;
    ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS created_by UUID NOT NULL;
    ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS updated_by UUID NOT NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'created_at' AND NOT (DATA_TYPE = 'timestamp' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'current_timestamp()')) THEN
        ALTER TABLE care.whitelists MODIFY COLUMN created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'updated_at' AND NOT (DATA_TYPE = 'timestamp' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'current_timestamp()' AND EXTRA = 'on update current_timestamp()')) THEN
        ALTER TABLE care.whitelists MODIFY COLUMN updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'created_by') THEN
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-created_by` FOREIGN KEY IF NOT EXISTS `fk-whitelists-created_by` (created_by) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'updated_by') THEN
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-updated_by` FOREIGN KEY IF NOT EXISTS `fk-whitelists-updated_by` (updated_by) REFERENCES care.users (id);
    END IF;
END;
