CREATE TABLE IF NOT EXISTS care.whitelisted_workers (
    whitelist_id INT NOT NULL,
    staff_id INT NOT NULL,
    PRIMARY KEY (whitelist_id, staff_id),
    KEY staff_id (staff_id)
);
