ALTER TABLE care.users MODIFY COLUMN user_type ENUM('ServiceUser', 'Staff', 'Candidate', 'Management', 'Company') NOT NULL;
