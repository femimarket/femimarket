DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'postcodes' AND column_name = 'id'
    ) THEN
        ALTER TABLE postcodes DROP CONSTRAINT postcodes_pkey;
        ALTER TABLE postcodes ADD COLUMN id BIGINT NOT NULL;
        ALTER TABLE postcodes DROP COLUMN country;
        ALTER TABLE postcodes ADD CONSTRAINT postcodes_pkey PRIMARY KEY (id);
    END IF;
END
$$;
