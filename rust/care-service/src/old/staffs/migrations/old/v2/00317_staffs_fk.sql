ALTER TABLE care.staffs
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (transport_mode_id) REFERENCES care.transport_modes (id);
