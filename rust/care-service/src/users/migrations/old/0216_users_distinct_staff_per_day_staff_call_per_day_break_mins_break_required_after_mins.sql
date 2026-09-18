ALTER TABLE care.users ADD COLUMN IF NOT EXISTS distinct_staff_per_day INT NULL;
ALTER TABLE care.users ADD COLUMN IF NOT EXISTS staff_call_per_day INT NULL;
ALTER TABLE care.users ADD COLUMN IF NOT EXISTS break_mins INT NULL;
ALTER TABLE care.users ADD COLUMN IF NOT EXISTS break_required_after_mins INT NULL;
ALTER TABLE care.users ADD COLUMN IF NOT EXISTS gender ENUM('Female', 'Male') NULL;
ALTER TABLE care.users ADD COLUMN IF NOT EXISTS transport ENUM('Public', 'Car', 'Scooter', 'Bike') NULL;
