CREATE TABLE IF NOT EXISTS care.new_hire_docs (
    id INT NOT NULL AUTO_INCREMENT PRIMARY KEY,
    candidate_id INT NOT NULL,
    kind VARCHAR(255) NOT NULL,
    file VARCHAR(255) NOT NULL,
    user_id INT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    KEY `fk-new_hire_docs-candidate_id` (candidate_id),
    KEY `fk-new_hire_docs-user_id` (user_id)
);
