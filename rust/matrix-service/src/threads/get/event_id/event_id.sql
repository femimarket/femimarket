SELECT id, post_id, event_id, created_at, updated_at
FROM matrix.threads
WHERE event_id = :event_id;
