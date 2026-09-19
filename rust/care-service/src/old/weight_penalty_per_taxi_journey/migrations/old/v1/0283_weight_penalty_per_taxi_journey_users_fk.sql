BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_per_taxi_journey DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_per_taxi_journey-user_id`;
    ALTER TABLE care.weight_penalty_per_taxi_journey ADD CONSTRAINT `fk-weight_penalty_per_taxi_journey-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_taxi_journey-user_id` (user_id) REFERENCES user.users (id);
END;
