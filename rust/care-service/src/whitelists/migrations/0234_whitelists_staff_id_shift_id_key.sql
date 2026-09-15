ALTER TABLE care.whitelists ADD UNIQUE KEY IF NOT EXISTS `uq-whitelists-staff_id-shift_id` (staff_id, shift_id);
