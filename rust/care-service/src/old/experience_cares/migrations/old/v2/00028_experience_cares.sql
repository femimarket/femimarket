CREATE TABLE IF NOT EXISTS care.experience_cares (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    experience_id INT NOT NULL,
    care_id VARCHAR(255) NOT NULL,
    note VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY care_id (care_id),
    KEY experience_id (experience_id)
);
