SELECT id, ST_Y(geom) AS lat, ST_X(geom) AS long
FROM postcodes
WHERE country = $1::char(2)
  AND replace(upper(id), ' ', '') = replace(upper($2::text), ' ', '');
