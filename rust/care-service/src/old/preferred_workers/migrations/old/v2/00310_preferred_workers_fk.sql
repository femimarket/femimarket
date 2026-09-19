ALTER TABLE care.preferred_workers
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (preference_id) REFERENCES care.preferences (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id);
