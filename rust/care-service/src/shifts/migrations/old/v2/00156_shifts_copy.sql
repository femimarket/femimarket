BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        DROP TABLE IF EXISTS care.shifts_new;
        CREATE TABLE care.shifts_new (
            id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
            service_user_id INT NULL,
            availability ENUM('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight') NOT NULL,
            earliest_start TIME NULL,
            latest_start TIME NULL,
            ideal_start TIME NULL,
            permissioned_from TIME NULL,
            permissioned_to TIME NULL,
            duration_mins INT NULL,
            max_late_mins INT NULL,
            staff1_id INT NULL,
            staff2_id INT NULL,
            staffs_required INT NOT NULL,
            reason VARCHAR(255) NOT NULL,
            created_by INT NULL,
            updated_by INT NULL,
            updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            weight INT NOT NULL DEFAULT 1,
            gender ENUM('Female', 'Male') NULL,
            staffs_early_leave_count INT NOT NULL DEFAULT 0,
            max_early_leave_min INT NOT NULL DEFAULT 0,
            status ENUM('Draft', 'Blueprint', 'Proposed', 'Active', 'Cancelled') NOT NULL DEFAULT 'Draft',
            start_time TIME NULL,
            end_time TIME NULL,
            parent_id INT NULL,
            shift_type ENUM('Breakfast30', 'Breakfast45', 'Breakfast60', 'Lunch30', 'Lunch45', 'Lunch60', 'Tea30', 'Tea45', 'Tea60', 'Bedtime30', 'Bedtime45', 'Bedtime60', 'LongHours', 'WakingNight', 'LiveIn') NULL,
            old_id UUID NULL,
            old_service_user_id UUID NULL,
            old_staff1_id UUID NULL,
            old_staff2_id UUID NULL,
            old_created_by UUID NULL,
            old_updated_by UUID NULL,
            old_parent_id UUID NULL,
            KEY `fk-shifts-created_by` (created_by),
            KEY `fk-shifts-parent_id` (parent_id),
            KEY `fk-shifts-staff1_id` (staff1_id),
            KEY `fk-shifts-staff2_id` (staff2_id),
            KEY `fk-shifts-updated_by` (updated_by),
            UNIQUE KEY `uq-shifts-service_user_id-availability` (service_user_id, availability)
        );
        INSERT INTO care.shifts_new (created_at, availability, earliest_start, latest_start, ideal_start, permissioned_from, permissioned_to, duration_mins, max_late_mins, staffs_required, reason, updated_at, weight, gender, staffs_early_leave_count, max_early_leave_min, status, start_time, end_time, shift_type, old_id, old_service_user_id, old_staff1_id, old_staff2_id, old_created_by, old_updated_by, old_parent_id) SELECT created_at, availability, earliest_start, latest_start, ideal_start, permissioned_from, permissioned_to, duration_mins, max_late_mins, staffs_required, reason, updated_at, weight, gender, staffs_early_leave_count, max_early_leave_min, status, start_time, end_time, shift_type, id, service_user_id, staff1_id, staff2_id, created_by, updated_by, parent_id FROM care.shifts ORDER BY id;
    END IF;
END;
