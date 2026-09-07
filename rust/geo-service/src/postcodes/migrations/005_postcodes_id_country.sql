DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'postcodes' AND column_name = 'postcode'
    ) THEN
        ALTER TABLE postcodes RENAME COLUMN id TO node_id;
        ALTER TABLE postcodes RENAME COLUMN postcode TO id;
    END IF;
END
$$;
UPDATE postcodes SET country = 'ZZ' WHERE country IS NULL;
ALTER TABLE postcodes ALTER COLUMN country SET NOT NULL;
DO $$
BEGIN
    IF (SELECT array_length(conkey, 1) FROM pg_constraint WHERE conname = 'postcodes_pkey') = 1 THEN
        ALTER TABLE postcodes DROP CONSTRAINT postcodes_pkey;
        ALTER TABLE postcodes ADD CONSTRAINT postcodes_pkey PRIMARY KEY (id, country);
    END IF;
END
$$;
