CREATE TABLE IF NOT EXISTS care.skills (
    id VARCHAR(255) NOT NULL PRIMARY KEY,
    care_id VARCHAR(255) NOT NULL,
    note VARCHAR(255) NOT NULL,
    KEY care_id (care_id)
);
