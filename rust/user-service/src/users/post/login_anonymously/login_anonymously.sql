BEGIN NOT ATOMIC
    DECLARE new_id UUID;
    SET new_id = UUID_v7();
    INSERT INTO user.users (id, user_type, created_by, updated_by, reason, username, password)
    VALUES (new_id, 'Candidate', new_id, new_id, 'logged in anonymously', :username, :password);
    SELECT * FROM user.users WHERE id = new_id;
END
