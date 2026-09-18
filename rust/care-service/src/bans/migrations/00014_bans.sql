CREATE TABLE IF NOT EXISTS care.bans (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    staff1_id INT NOT NULL,
    staff2_id INT NOT NULL,
    reason VARCHAR(255) NOT NULL,
    created_by INT NOT NULL,
    updated_by INT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    KEY `fk-bans-created_by` (created_by),
    KEY `fk-bans-staff1_id` (staff1_id),
    KEY `fk-bans-staff2_id` (staff2_id),
    KEY `fk-bans-updated_by` (updated_by)
) WITH SYSTEM VERSIONING;
