ALTER TABLE care.blacklisted_workers
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (blacklist_id) REFERENCES care.blacklists (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id);
