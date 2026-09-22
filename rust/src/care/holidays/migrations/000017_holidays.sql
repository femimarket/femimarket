CREATE TABLE IF NOT EXISTS holidays (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    staff_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    created_by INTEGER NOT NULL,
    updated_by INTEGER NOT NULL,
    availability TEXT NOT NULL CHECK (availability IN ('MondayMorning', 'MondayLunch', 'MondayTea', 'MondayEvening', 'MondayNight', 'TuesdayMorning', 'TuesdayLunch', 'TuesdayTea', 'TuesdayEvening', 'TuesdayNight', 'WednesdayMorning', 'WednesdayLunch', 'WednesdayTea', 'WednesdayEvening', 'WednesdayNight', 'ThursdayMorning', 'ThursdayLunch', 'ThursdayTea', 'ThursdayEvening', 'ThursdayNight', 'FridayMorning', 'FridayLunch', 'FridayTea', 'FridayEvening', 'FridayNight', 'SaturdayMorning', 'SaturdayLunch', 'SaturdayTea', 'SaturdayEvening', 'SaturdayNight', 'SundayMorning', 'SundayLunch', 'SundayTea', 'SundayEvening', 'SundayNight')),
    is_on INTEGER NOT NULL DEFAULT 0,
    UNIQUE (staff_id, availability),
    FOREIGN KEY (created_by) REFERENCES users (id),
    FOREIGN KEY (staff_id) REFERENCES users (id),
    FOREIGN KEY (updated_by) REFERENCES users (id)
) STRICT;
