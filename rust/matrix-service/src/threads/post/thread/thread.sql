INSERT INTO matrix.threads (post_id, event_id)
VALUES (:post_id, :event_id)
RETURNING id, post_id, event_id, created_at, updated_at;
