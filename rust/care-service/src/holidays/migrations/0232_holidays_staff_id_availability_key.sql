ALTER TABLE care.holidays ADD UNIQUE KEY IF NOT EXISTS `uq-holidays-staff_id` (staff_id, availability);
