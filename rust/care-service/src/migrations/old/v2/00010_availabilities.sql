CREATE TABLE IF NOT EXISTS care.availabilities (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    staff_id INT NOT NULL,
    from_date DATE NOT NULL,
    `to_date` DATE NOT NULL,
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_note VARCHAR(255) NULL,
    updated_at TIMESTAMP NULL,
    approved_note VARCHAR(255) NULL,
    approved TIMESTAMP NULL,
    KEY `fk-availabilities-user_id` (user_id),
    KEY staff_id (staff_id)
);
