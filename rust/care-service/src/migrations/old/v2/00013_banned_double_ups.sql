CREATE TABLE IF NOT EXISTS care.banned_double_ups (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    staff_id INT NOT NULL,
    partner_id INT NOT NULL,
    from_date DATE NOT NULL,
    `to_date` DATE NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_note VARCHAR(255) NULL,
    updated_at TIMESTAMP NULL,
    KEY `fk-banned_double_ups-user_id` (user_id),
    KEY partner_id (partner_id),
    KEY staff_id (staff_id)
);
