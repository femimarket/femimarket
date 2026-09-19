ALTER TABLE care.whitelisted_workers
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (whitelist_id) REFERENCES care.whitelists (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id);
