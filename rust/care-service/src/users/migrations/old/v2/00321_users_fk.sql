ALTER TABLE care.users
    ADD CONSTRAINT users_company_id FOREIGN KEY IF NOT EXISTS (company_id) REFERENCES care.users (id),
    ADD CONSTRAINT users_created_by FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES care.users (id),
    ADD CONSTRAINT users_matrix_id FOREIGN KEY IF NOT EXISTS (matrix_id) REFERENCES matrix.users (id),
    ADD CONSTRAINT users_updated_by FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES care.users (id);
