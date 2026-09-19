ALTER TABLE care.skills
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (care_id) REFERENCES care.cares (id);
