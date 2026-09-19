CREATE TABLE IF NOT EXISTS care.whitelists (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    reason VARCHAR(255) NOT NULL,
    created_by INT NOT NULL,
    updated_by INT NOT NULL,
    staff_id INT NOT NULL,
    shift_id INT NOT NULL,
    KEY `fk-whitelists-created_by` (created_by),
    KEY `fk-whitelists-shift_id` (shift_id),
    KEY `fk-whitelists-updated_by` (updated_by),
    UNIQUE KEY `uq-whitelists-staff_id-shift_id` (staff_id, shift_id)
) WITH SYSTEM VERSIONING;
