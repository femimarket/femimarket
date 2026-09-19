CREATE TABLE IF NOT EXISTS care.early_leave_rules (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    shift_id INT NOT NULL,
    max_early_leave_mins INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-early_leave_rules-shift_id` (shift_id),
    KEY `fk-early_leave_rules-user_id` (user_id)
);
