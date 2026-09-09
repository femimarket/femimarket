BEGIN NOT ATOMIC
    IF (SELECT TABLE_TYPE FROM information_schema.tables WHERE table_schema = 'care' AND table_name = 'users') <> 'SYSTEM VERSIONED' THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'care.users is not system versioned';
    END IF;
END;
