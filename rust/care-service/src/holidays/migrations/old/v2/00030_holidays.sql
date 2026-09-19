CREATE TABLE IF NOT EXISTS care.holidays (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    staff_id INT NOT NULL,
    reason VARCHAR(255) NOT NULL,
    created_by INT NOT NULL,
    updated_by INT NOT NULL,
    availability ENUM('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight') NOT NULL,
    is_on BOOLEAN NOT NULL DEFAULT 0,
    KEY `fk-holidays-created_by` (created_by),
    KEY `fk-holidays-updated_by` (updated_by),
    UNIQUE KEY `uq-holidays-staff_id` (staff_id, availability),
    UNIQUE KEY `uq-holidays-staff_id-availability` (staff_id, availability)
);
