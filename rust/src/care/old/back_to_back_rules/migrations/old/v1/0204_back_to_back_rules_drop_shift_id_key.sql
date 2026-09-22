BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-shift1_id`;
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `back_to_back_rules_ibfk_1`;
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `1`;
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-shift2_id`;
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `back_to_back_rules_ibfk_2`;
        ALTER TABLE IF EXISTS care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `2`;
    END IF;
END;
