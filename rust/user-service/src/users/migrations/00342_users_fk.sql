ALTER TABLE user.users
    ADD CONSTRAINT users_company_id FOREIGN KEY IF NOT EXISTS (company_id) REFERENCES user.users (id),
    ADD CONSTRAINT users_created_by FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT users_updated_by FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
