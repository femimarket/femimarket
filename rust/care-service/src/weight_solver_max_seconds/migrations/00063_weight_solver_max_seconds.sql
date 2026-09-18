CREATE TABLE IF NOT EXISTS care.weight_solver_max_seconds (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    seconds INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-weight_solver_max_seconds-user_id` (user_id)
);
