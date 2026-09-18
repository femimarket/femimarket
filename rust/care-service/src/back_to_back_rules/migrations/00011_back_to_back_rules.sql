CREATE TABLE IF NOT EXISTS care.back_to_back_rules (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    shift1_id INT NOT NULL,
    shift2_id INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-back_to_back_rules-shift1_id` (shift1_id),
    KEY `fk-back_to_back_rules-shift2_id` (shift2_id),
    KEY `fk-back_to_back_rules-user_id` (user_id)
);
