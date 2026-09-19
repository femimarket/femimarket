CREATE TABLE IF NOT EXISTS care.preferred_workers (
    preference_id INT NOT NULL,
    staff_id INT NOT NULL,
    PRIMARY KEY (preference_id, staff_id),
    KEY staff_id (staff_id)
);
