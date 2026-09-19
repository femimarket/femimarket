CREATE TABLE IF NOT EXISTS care.weight_solver_workers (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    workers INT NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-weight_solver_workers-user_id` (user_id)
);
