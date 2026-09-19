CREATE TABLE IF NOT EXISTS care.carer_rules (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    shift_id INT NOT NULL,
    requires_gender VARCHAR(255) NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    cancelled_note VARCHAR(255) NULL,
    cancelled_at TIMESTAMP NULL,
    KEY `fk-carer_rules-shift_id` (shift_id),
    KEY `fk-carer_rules-user_id` (user_id)
);
