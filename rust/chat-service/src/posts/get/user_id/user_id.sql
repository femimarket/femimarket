SELECT id, user_id, body, created_at, updated_at
FROM chat.posts
WHERE user_id = :user_id
ORDER BY created_at;
