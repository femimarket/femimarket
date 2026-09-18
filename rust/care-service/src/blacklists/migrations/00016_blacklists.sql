CREATE TABLE IF NOT EXISTS care.blacklists (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_note VARCHAR(255) NULL,
    updated_at TIMESTAMP NULL,
    KEY `fk-blacklists-user_id` (user_id)
);
