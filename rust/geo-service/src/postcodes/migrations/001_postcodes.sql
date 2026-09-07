CREATE TABLE IF NOT EXISTS postcodes (
    country TEXT NOT NULL,
    postcode TEXT NOT NULL,
    geom GEOMETRY(Point, 4326) NOT NULL,
    PRIMARY KEY (country, postcode)
);
