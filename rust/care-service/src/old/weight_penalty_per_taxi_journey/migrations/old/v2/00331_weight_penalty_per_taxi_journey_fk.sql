ALTER TABLE care.weight_penalty_per_taxi_journey
    ADD CONSTRAINT `fk-weight_penalty_per_taxi_journey-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
