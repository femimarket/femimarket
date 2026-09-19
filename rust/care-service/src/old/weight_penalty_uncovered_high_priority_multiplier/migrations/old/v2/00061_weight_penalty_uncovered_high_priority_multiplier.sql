CREATE TABLE IF NOT EXISTS care.weight_penalty_uncovered_high_priority_multiplier (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    multiplier DOUBLE NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` (user_id)
);
