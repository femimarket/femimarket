BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-double_up_id`;
        ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `shifts_ibfk_6`;
        ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `6`;
        ALTER TABLE care.shifts MODIFY COLUMN id VARCHAR(36) NOT NULL;
        ALTER TABLE care.shifts MODIFY COLUMN id UUID NOT NULL DEFAULT UUID_v7();
        ALTER TABLE care.shifts MODIFY COLUMN double_up_id VARCHAR(36) NULL;
        ALTER TABLE care.shifts MODIFY COLUMN double_up_id UUID NULL;
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-double_up_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-double_up_id` (double_up_id) REFERENCES care.shifts (id);
    END IF;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS service_user_id UUID NOT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS availability ENUM('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight') NOT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS shift_type ENUM('breakfast30', 'breakfast45', 'breakfast60', 'lunch30', 'lunch45', 'lunch60', 'tea30', 'tea45', 'tea60', 'bedtime30', 'bedtime45', 'bedtime60', 'long_hours', 'waking_night', 'live_in') NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS earliest_start TIME NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS latest_start TIME NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS ideal_start TIME NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS permissioned_from TIME NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS permissioned_to TIME NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS duration_mins INT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS max_late_mins INT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS staff1_id UUID NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS staff2_id UUID NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS staffs_required INT NOT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS status ENUM('Draft', 'Active', 'Cancelled') NOT NULL DEFAULT 'Draft';
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS reason VARCHAR(255) NOT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS created_by UUID NOT NULL;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS updated_by UUID NOT NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'created_at' AND NOT (DATA_TYPE = 'timestamp' AND IS_NULLABLE = 'NO' AND COLUMN_DEFAULT <=> 'current_timestamp()')) THEN
        ALTER TABLE care.shifts MODIFY COLUMN created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP;
    END IF;
    ALTER TABLE care.shifts ADD COLUMN IF NOT EXISTS updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'service_user_id') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-service_user_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-service_user_id` (service_user_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'staff1_id') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-staff1_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-staff1_id` (staff1_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'staff2_id') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-staff2_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-staff2_id` (staff2_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'created_by') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-created_by` FOREIGN KEY IF NOT EXISTS `fk-shifts-created_by` (created_by) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'updated_by') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-updated_by` FOREIGN KEY IF NOT EXISTS `fk-shifts-updated_by` (updated_by) REFERENCES care.users (id);
    END IF;
    ALTER TABLE care.shifts ADD UNIQUE KEY IF NOT EXISTS `uq-shifts-service_user_id-availability` (service_user_id, availability);
END;
