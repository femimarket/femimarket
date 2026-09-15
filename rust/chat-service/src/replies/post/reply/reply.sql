INSERT INTO chat.replies (post_id, user_id, body)
VALUES (:post_id, :user_id, :body)
RETURNING id, post_id, user_id, body, created_at, updated_at;
