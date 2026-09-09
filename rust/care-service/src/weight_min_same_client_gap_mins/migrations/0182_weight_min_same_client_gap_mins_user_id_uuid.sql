ALTER TABLE IF EXISTS care.weight_min_same_client_gap_mins MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_min_same_client_gap_mins ADD CONSTRAINT `fk-weight_min_same_client_gap_mins-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_min_same_client_gap_mins-user_id` (user_id) REFERENCES care.users (id);
