ALTER TABLE IF EXISTS care.weight_penalty_per_taxi_journey MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_per_taxi_journey ADD CONSTRAINT `fk-weight_penalty_per_taxi_journey-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_taxi_journey-user_id` (user_id) REFERENCES care.users (id);
