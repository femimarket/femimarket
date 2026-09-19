CREATE TABLE IF NOT EXISTS care.weight_min_same_client_gap_mins (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    mins INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-weight_min_same_client_gap_mins-user_id` (user_id)
);
