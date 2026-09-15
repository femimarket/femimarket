INSERT INTO chat.posts (user_id, body)
VALUES (:user_id, :body)
RETURNING id, user_id, body, created_at, updated_at;
