-- Idempotent lookup + sample listing seed for local development.

INSERT INTO role (name)
SELECT v.name
FROM (VALUES ('Admin'), ('Agent'), ('User')) AS v(name)
WHERE NOT EXISTS (SELECT 1 FROM role r WHERE r.name = v.name);

INSERT INTO listing_type (title, sort_order, is_visible)
SELECT v.title, v.sort_order, TRUE
FROM (VALUES
    ('Sale', 1),
    ('Rent', 2)
) AS v(title, sort_order)
WHERE NOT EXISTS (SELECT 1 FROM listing_type t WHERE t.title = v.title);

INSERT INTO listing_status (title, sort_order, is_visible)
SELECT v.title, v.sort_order, TRUE
FROM (VALUES
    ('Draft', 1),
    ('Published', 2),
    ('Archived', 3)
) AS v(title, sort_order)
WHERE NOT EXISTS (SELECT 1 FROM listing_status s WHERE s.title = v.title);

INSERT INTO category (title, sort_order, is_visible)
SELECT v.title, v.sort_order, TRUE
FROM (VALUES
    ('Residential', 1),
    ('Commercial', 2),
    ('Land', 3)
) AS v(title, sort_order)
WHERE NOT EXISTS (SELECT 1 FROM category c WHERE c.title = v.title);

INSERT INTO sub_category (category_id, title, sort_order, is_visible)
SELECT c.id, v.title, v.sort_order, TRUE
FROM (VALUES
    ('Residential', 'Flat', 1),
    ('Residential', 'House', 2),
    ('Commercial', 'Office', 1),
    ('Land', 'Plot', 1)
) AS v(category_title, title, sort_order)
JOIN category c ON c.title = v.category_title
WHERE NOT EXISTS (
    SELECT 1 FROM sub_category s
    WHERE s.category_id = c.id AND s.title = v.title
);

INSERT INTO country (title, sort_order, is_visible)
SELECT 'Demo Country', 1, TRUE
WHERE NOT EXISTS (SELECT 1 FROM country WHERE title = 'Demo Country');

INSERT INTO region (country_id, title, sort_order, is_visible)
SELECT c.id, 'Demo Region', 1, TRUE
FROM country c
WHERE c.title = 'Demo Country'
  AND NOT EXISTS (
      SELECT 1 FROM region r WHERE r.country_id = c.id AND r.title = 'Demo Region'
  );

INSERT INTO city (region_id, title, sort_order, is_visible)
SELECT r.id, 'Demo City', 1, TRUE
FROM region r
JOIN country c ON c.id = r.country_id
WHERE c.title = 'Demo Country' AND r.title = 'Demo Region'
  AND NOT EXISTS (
      SELECT 1 FROM city ci WHERE ci.region_id = r.id AND ci.title = 'Demo City'
  );

INSERT INTO listing (
    listing_type_id,
    listing_status_id,
    category_id,
    sub_category_id,
    title,
    description,
    price,
    is_for_sale,
    is_for_rent,
    is_visible,
    rooms,
    total_area
)
SELECT
    lt.id,
    ls.id,
    c.id,
    sc.id,
    'Sunny two-room flat downtown',
    'Bright two-room apartment on the fifth floor of a well-kept 1990s building, a short walk from cafes, shops and tram stops. The south-facing living room has tall windows and opens onto a separate kitchen with space for a dining table. The bedroom fits a double bed and a wardrobe, and the bathroom has a shower and a washing machine connection. Oak parquet floors, double glazing and central heating. A shared bicycle storage room is available in the building.',
    389000.00,
    TRUE,
    FALSE,
    TRUE,
    2,
    54.50
FROM listing_type lt
JOIN listing_status ls ON ls.title = 'Published'
JOIN category c ON c.title = 'Residential'
JOIN sub_category sc ON sc.category_id = c.id AND sc.title = 'Flat'
WHERE lt.title = 'Sale'
  AND NOT EXISTS (
      SELECT 1 FROM listing l WHERE l.title = 'Sunny two-room flat downtown'
  );

INSERT INTO listing_geo (listing_id, country_id, region_id, city_id, address, show_map)
SELECT l.id, co.id, r.id, ci.id, '1 Demo Street', TRUE
FROM listing l
JOIN country co ON co.title = 'Demo Country'
JOIN region r ON r.country_id = co.id AND r.title = 'Demo Region'
JOIN city ci ON ci.region_id = r.id AND ci.title = 'Demo City'
WHERE l.title = 'Sunny two-room flat downtown'
  AND NOT EXISTS (SELECT 1 FROM listing_geo g WHERE g.listing_id = l.id);

INSERT INTO spec_flat (listing_id, rooms, total_area, living_area, kitchen_area, floor_num, total_floors)
SELECT l.id, 2, 54.50, 32.00, 8.50, 5, 9
FROM listing l
WHERE l.title = 'Sunny two-room flat downtown'
  AND NOT EXISTS (SELECT 1 FROM spec_flat s WHERE s.listing_id = l.id);

-- Demo content refresh for the sample listing. Runs on every start, so existing
-- rows are brought in line with the seed above without creating duplicates.
UPDATE country SET title = 'Netherlands' WHERE title = 'Demo Country';
UPDATE region SET title = 'North Holland' WHERE title = 'Demo Region';
UPDATE city SET title = 'Amsterdam' WHERE title = 'Demo City';

UPDATE listing
SET description = 'Bright two-room apartment on the fifth floor of a well-kept 1990s building, a short walk from cafes, shops and tram stops. The south-facing living room has tall windows and opens onto a separate kitchen with space for a dining table. The bedroom fits a double bed and a wardrobe, and the bathroom has a shower and a washing machine connection. Oak parquet floors, double glazing and central heating. A shared bicycle storage room is available in the building.',
    price = 389000.00,
    has_central_heating = TRUE,
    has_central_water = TRUE,
    has_internet = TRUE,
    status_label = 'Available',
    updated_at = NOW()
WHERE title = 'Sunny two-room flat downtown';

UPDATE listing_geo
SET address = 'Near Javastraat, Indische Buurt'
WHERE address = '1 Demo Street'
  AND listing_id IN (SELECT id FROM listing WHERE title = 'Sunny two-room flat downtown');

UPDATE spec_flat
SET bathroom_type = 'Shower',
    balcony = FALSE,
    window_view = 'Courtyard and trees',
    heating_type = 'Central heating',
    repair_state = 'Good condition, renovated kitchen'
WHERE listing_id IN (SELECT id FROM listing WHERE title = 'Sunny two-room flat downtown');

INSERT INTO listing_image (listing_id, url, title, sort_order)
SELECT l.id, '/images/listing-1-sunny-flat.jpg', 'Sunny living room with tall windows', 0
FROM listing l
WHERE l.title = 'Sunny two-room flat downtown'
  AND NOT EXISTS (SELECT 1 FROM listing_image img WHERE img.listing_id = l.id);
