ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-carer_id`;
ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-service_user_id`;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS carer_id;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS service_user_id;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS availability;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS note;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS user_id;
ALTER TABLE care.whitelists DROP COLUMN IF EXISTS updated_note;
