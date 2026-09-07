CREATE TABLE IF NOT EXISTS osm (
    id TEXT,
    geom GEOMETRY(Geometry, 4326),
    tags JSONB
);
