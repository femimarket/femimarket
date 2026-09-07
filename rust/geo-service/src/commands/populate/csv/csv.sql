INSERT INTO postcodes (id, geom, country)
SELECT id, ST_SetSRID(ST_MakePoint(long, lat), 4326), $4::char(2)
FROM unnest($1::text[], $2::float8[], $3::float8[]) AS row (id, long, lat)
ON CONFLICT (id, country) DO UPDATE SET geom = EXCLUDED.geom;
