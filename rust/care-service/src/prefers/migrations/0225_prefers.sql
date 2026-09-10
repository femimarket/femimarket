CREATE TABLE IF NOT EXISTS care.prefers (
    id UUID NOT NULL DEFAULT UUID_v7() PRIMARY KEY,
    staff_id UUID NOT NULL,
    shift_id UUID NOT NULL,
    reason VARCHAR(255) NOT NULL,
    created_by UUID NOT NULL,
    updated_by UUID NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    CONSTRAINT `fk-prefers-staff_id` FOREIGN KEY (staff_id) REFERENCES care.users (id),
    CONSTRAINT `fk-prefers-shift_id` FOREIGN KEY (shift_id) REFERENCES care.shifts (id),
    CONSTRAINT `fk-prefers-created_by` FOREIGN KEY (created_by) REFERENCES care.users (id),
    CONSTRAINT `fk-prefers-updated_by` FOREIGN KEY (updated_by) REFERENCES care.users (id)
) WITH SYSTEM VERSIONING;
