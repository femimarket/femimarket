CREATE TABLE IF NOT EXISTS care.blacklisted_workers (
    blacklist_id INT NOT NULL,
    staff_id INT NOT NULL,
    PRIMARY KEY (blacklist_id, staff_id),
    KEY staff_id (staff_id)
);
