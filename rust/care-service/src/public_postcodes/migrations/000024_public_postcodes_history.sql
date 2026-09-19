CREATE TABLE IF NOT EXISTS public_postcodes_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    postcode_id TEXT NOT NULL,
    public_postcode_id TEXT NOT NULL,
    note TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    history_id TEXT NOT NULL
) STRICT;
CREATE TRIGGER IF NOT EXISTS public_postcodes_history AFTER UPDATE ON public_postcodes FOR EACH ROW BEGIN
    INSERT INTO public_postcodes_history (postcode_id, public_postcode_id, note, user_id, created_at, history_id) VALUES (OLD.postcode_id, OLD.public_postcode_id, OLD.note, OLD.user_id, OLD.created_at, OLD.postcode_id);
END;
