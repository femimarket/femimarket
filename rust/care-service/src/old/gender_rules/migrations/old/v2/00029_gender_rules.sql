CREATE TABLE IF NOT EXISTS care.gender_rules (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    requires_gender VARCHAR(255) NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-gender_rules-user_id` (user_id)
);
