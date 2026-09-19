CREATE TABLE IF NOT EXISTS care.bans (
    id UUID NOT NULL DEFAULT UUID_v7() PRIMARY KEY,
    staff1_id UUID NOT NULL,
    staff2_id UUID NOT NULL,
    reason VARCHAR(255) NOT NULL,
    created_by UUID NOT NULL,
    updated_by UUID NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    CONSTRAINT `fk-bans-staff1_id` FOREIGN KEY (staff1_id) REFERENCES care.users (id),
    CONSTRAINT `fk-bans-staff2_id` FOREIGN KEY (staff2_id) REFERENCES care.users (id),
    CONSTRAINT `fk-bans-created_by` FOREIGN KEY (created_by) REFERENCES care.users (id),
    CONSTRAINT `fk-bans-updated_by` FOREIGN KEY (updated_by) REFERENCES care.users (id)
) WITH SYSTEM VERSIONING;
