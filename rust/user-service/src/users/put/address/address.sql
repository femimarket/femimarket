UPDATE user.users
SET address_line1 = :address_line1, address_line2 = :address_line2, town = :town, postcode = :postcode, country = :country, reason = :reason, updated_by = :updated_by
WHERE id = :id;
