CREATE TABLE IF NOT EXISTS care.weight_penalty_per_minute_permissioned_stretch (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    penalty INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-weight_penalty_per_minute_permissioned_stretch-user_id` (user_id)
);
