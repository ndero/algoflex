PRAGMA foreign_keys = ON;

CREATE TABLE test_config (
    ordered INTEGER NOT NULL CHECK (ordered IN (0, 1))
);

-- Results must be sorted by sampled_at in ascending order.
INSERT INTO test_config (ordered) VALUES (1);

CREATE TABLE monitoring_sites (
    id           INTEGER PRIMARY KEY,
    station_code TEXT NOT NULL UNIQUE,
    station_name TEXT NOT NULL,
    water_body   TEXT NOT NULL,
    county       TEXT NOT NULL
);

INSERT INTO monitoring_sites (id, station_code, station_name, water_body, county) VALUES
    (1, 'RIV-001',  'Upper Tana Monitoring Station',    'Tana River',    'Nyeri'),
    (2, 'RIV-002',  'Lower Mathioya Monitoring Station', 'Mathioya River','Muranga'),
    (3, 'RIV-003',  'Sagana Monitoring Station',         'Sagana River',  'Kirinyaga'),
    (4, 'LAKE-001', 'Lake Elementaita Station',          'Lake Elementaita', 'Nakuru'),
    (5, 'X-RIV-004','Forest Reserve Monitoring Station', 'Tana River',    'Nyeri'),
    (6, 'RIVER-005','Riverine Wetland Station',           'Ewaso Ngiro',   'Laikipia'),
    (7, 'RIVX-006', 'Experimental Stream Station',        'Local Stream', 'Kiambu');

CREATE TABLE water_samples (
    id           INTEGER PRIMARY KEY,
    site_id      INTEGER NOT NULL REFERENCES monitoring_sites(id),
    turbidity_ntu REAL,
    ph_level     REAL,
    sampled_at   TEXT NOT NULL
);

INSERT INTO water_samples (id, site_id, turbidity_ntu, ph_level, sampled_at) VALUES

    -- Valid samples: RIV- prefix and turbidity within the inclusive range.
    (205, 1, 12.5, 7.1, '2026-05-02 09:00:00'),
    (101, 1, 5.0,  7.2, '2026-05-01 08:00:00'),
    (310, 2, 25.0, 6.9, '2026-05-03 10:00:00'),
    (407, 3, 5.01, 7.0, '2026-05-02 10:00:00'),
    (408, 3, 24.99, 7.3, '2026-05-02 11:00:00'),
    (409, 3, 18.0,  7.1, '2026-05-03 09:00:00'),

    -- Invalid turbidity: just below the lower boundary.
    (215, 2, 4.99, 7.0, '2026-05-04 08:00:00'),

    -- Invalid turbidity: just above the upper boundary.
    (216, 2, 25.01, 7.0, '2026-05-05 08:00:00'),

    -- Invalid station code: does not start with RIV-.
    (402, 4, 10.0, 7.2, '2026-05-01 07:00:00'),
    (403, 5, 10.0, 7.1, '2026-05-01 09:00:00'),

    -- Starts with RIV but does not match the literal RIV- prefix.
    (404, 6, 10.0, 7.0, '2026-05-01 10:00:00'),
    (405, 7, 10.0, 7.1, '2026-05-01 11:00:00'),

    -- NULL turbidity should not satisfy BETWEEN.
    (406, 1, NULL, 7.2, '2026-05-06 08:00:00');

-- Expected results:
-- Only samples from stations with station_code LIKE 'RIV-%'
-- and turbidity_ntu BETWEEN 5 AND 25 are included.
--
-- Expected sample IDs in chronological order:
--   101, 205, 407, 408, 409, 310
--
-- Boundary checks:
--   101: turbidity = 5.0   -> included (lower boundary)
--   310: turbidity = 25.0  -> included (upper boundary)
--   215: turbidity = 4.99  -> excluded
--   216: turbidity = 25.01 -> excluded
--
-- LIKE checks:
--   RIV-001 -> included
--   RIV-002 -> included
--   RIV-003 -> included
--   LAKE-001 -> excluded
--   X-RIV-004 -> excluded
--   RIVER-005 -> excluded
--   RIVX-006 -> excluded

CREATE TABLE expected_results (
    position     INTEGER PRIMARY KEY,
    sample_id    INTEGER NOT NULL,
    station_code TEXT NOT NULL,
    station_name TEXT NOT NULL,
    turbidity_ntu REAL NOT NULL,
    sampled_at   TEXT NOT NULL
);

INSERT INTO expected_results (
    position,
    sample_id,
    station_code,
    station_name,
    turbidity_ntu,
    sampled_at
) VALUES
    (1, 101, 'RIV-001', 'Upper Tana Monitoring Station',
        5.0, '2026-05-01 08:00:00'),

    (2, 205, 'RIV-001', 'Upper Tana Monitoring Station',
        12.5, '2026-05-02 09:00:00'),

    (3, 407, 'RIV-003', 'Sagana Monitoring Station',
        5.01, '2026-05-02 10:00:00'),

    (4, 408, 'RIV-003', 'Sagana Monitoring Station',
        24.99, '2026-05-02 11:00:00'),

    (5, 409, 'RIV-003', 'Sagana Monitoring Station',
        18.0, '2026-05-03 09:00:00'),

    (6, 310, 'RIV-002', 'Lower Mathioya Monitoring Station',
        25.0, '2026-05-03 10:00:00');