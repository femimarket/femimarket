BEGIN NOT ATOMIC
    DECLARE actor VARCHAR(255);
    SET actor = (SELECT id FROM (SELECT id FROM care.users WHERE matrix_id = :matrix_id AND (user_type = 'Management' OR id = :id) LIMIT 1) AS c);
    IF actor IS NULL THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'management may set any address, everyone else only their own';
    END IF;
    UPDATE care.users
    SET address_line1 = :address_line1, address_line2 = :address_line2, town = :town, postcode = :postcode, country = :country, reason = :reason, updated_by = actor
    WHERE id = :id;
END
