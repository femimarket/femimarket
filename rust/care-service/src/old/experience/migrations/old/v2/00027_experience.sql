CREATE TABLE IF NOT EXISTS care.experience (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    user_id INT NULL,
    staff_id INT NULL,
    note VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-experience-user_id` (user_id),
    KEY staff_id (staff_id)
);
