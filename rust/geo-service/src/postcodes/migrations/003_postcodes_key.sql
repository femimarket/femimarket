DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'postcodes_pkey'
        AND conkey = ARRAY[(SELECT attnum FROM pg_attribute WHERE attrelid = 'postcodes'::regclass AND attname = 'id')]
    ) THEN
        ALTER TABLE postcodes DROP CONSTRAINT postcodes_pkey;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'postcodes_pkey') THEN
        ALTER TABLE postcodes ADD CONSTRAINT postcodes_pkey PRIMARY KEY (postcode);
    END IF;
END
$$;
