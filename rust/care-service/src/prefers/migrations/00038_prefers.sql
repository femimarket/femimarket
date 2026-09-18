CREATE TABLE IF NOT EXISTS care.prefers (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    staff_id INT NOT NULL,
    shift_id INT NOT NULL,
    reason VARCHAR(255) NOT NULL,
    created_by INT NOT NULL,
    updated_by INT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    KEY `fk-prefers-created_by` (created_by),
    KEY `fk-prefers-shift_id` (shift_id),
    KEY `fk-prefers-staff_id` (staff_id),
    KEY `fk-prefers-updated_by` (updated_by)
) WITH SYSTEM VERSIONING;
