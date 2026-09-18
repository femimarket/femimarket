ALTER TABLE care.experience_cares
    ADD KEY IF NOT EXISTS experience_id (experience_id),
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (experience_id) REFERENCES care.experience (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (care_id) REFERENCES care.cares (id);
