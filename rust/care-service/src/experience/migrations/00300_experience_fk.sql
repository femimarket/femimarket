ALTER TABLE care.experience
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `fk-experience-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
