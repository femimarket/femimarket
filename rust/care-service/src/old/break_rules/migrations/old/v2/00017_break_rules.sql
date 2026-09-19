CREATE TABLE IF NOT EXISTS care.break_rules (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    staff_id INT NOT NULL,
    break_mins INT NOT NULL,
    break_required_after_mins INT NOT NULL,
    from_date DATE NOT NULL,
    `to_date` DATE NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_note VARCHAR(255) NULL,
    updated_at TIMESTAMP NULL,
    KEY `fk-break_rules-user_id` (user_id),
    KEY staff_id (staff_id)
);
