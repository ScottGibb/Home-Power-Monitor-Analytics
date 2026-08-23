SELECT
    EXISTS(
        SELECT
            1
        FROM
            devices
        WHERE
            id = $1
    ) AS "device_exists!",
    COALESCE(SUM(es.energy_wh), 0.0) :: real AS "energy_wh!",
    COUNT(*) :: bigint AS "sample_count!",
    MIN(start_reading.measured_at) AS coverage_start,
    MAX(end_reading.measured_at) AS coverage_end,
    COALESCE(MAX(es.duration_seconds), 0.0) :: double precision AS "largest_gap_seconds!",
    COALESCE(BOOL_OR(es.duration_seconds > $4), FALSE) AS "has_excessive_gap!"
FROM
    energy_samples AS es
    JOIN raw_readings AS start_reading ON start_reading.id = es.start_raw_reading_id
    JOIN raw_readings AS end_reading ON end_reading.id = es.end_raw_reading_id
WHERE
    es.device_id = $1
    AND end_reading.measured_at > $2
    AND start_reading.measured_at < $3;