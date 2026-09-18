CREATE TABLE IF NOT EXISTS care.dbs_update (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    dbs_id INT NOT NULL,
    status VARCHAR(255) NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY dbs_id (dbs_id),
    KEY `fk-dbs_update-user_id` (user_id)
);
