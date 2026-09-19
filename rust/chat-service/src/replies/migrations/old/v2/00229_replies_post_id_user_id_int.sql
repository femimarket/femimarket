BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'chat' AND TABLE_NAME = 'replies' AND DATA_TYPE = 'uuid') THEN
        UPDATE chat.replies_new AS child JOIN chat.posts_new AS parent ON child.old_post_id = parent.old_id SET child.post_id = parent.id;
        UPDATE chat.replies_new AS child JOIN user.users_new AS parent ON child.old_user_id = parent.old_id SET child.user_id = parent.id;
    END IF;
END;
