SELECT * FROM chat.posts WHERE thread_id = :thread_id OR parent_thread_id = :thread_id;
