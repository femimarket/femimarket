ALTER TABLE care.activity_links
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (activity_id) REFERENCES care.activities (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (sub_activity_id) REFERENCES care.activities (id);
