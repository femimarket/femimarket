ALTER TABLE care.supervisors
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (supervision_id) REFERENCES care.supervisions (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (supervisor_staff_id) REFERENCES care.staffs (id);
