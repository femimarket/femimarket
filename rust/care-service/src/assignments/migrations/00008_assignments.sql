CREATE TABLE IF NOT EXISTS care.assignments (
    rota_id INT NOT NULL,
    shift_id INT NOT NULL,
    staff_id INT NOT NULL,
    assignment_type_id VARCHAR(255) NOT NULL,
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    note VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    PRIMARY KEY (rota_id, shift_id, staff_id),
    KEY assignment_type_id (assignment_type_id),
    KEY `fk-assignments-shift_id` (shift_id),
    KEY `fk-assignments-user_id` (user_id),
    KEY staff_id (staff_id)
);
