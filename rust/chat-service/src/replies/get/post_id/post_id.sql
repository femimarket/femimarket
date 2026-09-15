SELECT id, post_id, user_id, body, created_at, updated_at
FROM chat.replies
WHERE post_id = :post_id
ORDER BY created_at;
