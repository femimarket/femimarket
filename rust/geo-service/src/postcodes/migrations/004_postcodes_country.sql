ALTER TABLE postcodes ADD COLUMN IF NOT EXISTS country CHAR(2) REFERENCES country (id);
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'postcodes' AND column_name = 'postcode'
    ) THEN
        ALTER TABLE postcodes ALTER COLUMN id DROP NOT NULL;
    END IF;
END
$$;
