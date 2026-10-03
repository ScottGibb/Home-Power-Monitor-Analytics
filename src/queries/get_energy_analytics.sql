WITH buckets AS (
    SELECT start_time,
           LEAST(start_time + make_interval(secs => COALESCE($4, EXTRACT(EPOCH FROM $3::timestamptz - $2::timestamptz)::double precision)), $3) AS end_time
    FROM generate_series($2::timestamptz, $3::timestamptz,
         make_interval(secs => COALESCE($4::double precision, EXTRACT(EPOCH FROM $3::timestamptz - $2::timestamptz)::double precision))) AS start_time
    WHERE start_time < $3
), samples AS (
    SELECT es.id, es.energy_wh::double precision AS energy_wh,
           s.measured_at AS start_time, e.measured_at AS end_time,
           EXTRACT(EPOCH FROM e.measured_at - s.measured_at)::double precision AS seconds
    FROM energy_samples AS es
    JOIN raw_readings AS s ON s.id = es.start_raw_reading_id
    JOIN raw_readings AS e ON e.id = es.end_raw_reading_id
    WHERE es.device_id = $1 AND e.measured_at > $2 AND s.measured_at < $3
          AND e.measured_at > s.measured_at AND es.duration_seconds > 0
), clipped AS (
    SELECT b.start_time AS bucket_start, b.end_time AS bucket_end, s.id,
           GREATEST(s.start_time, b.start_time) AS start_time,
           LEAST(s.end_time, b.end_time) AS end_time,
           s.seconds,
           s.energy_wh * EXTRACT(EPOCH FROM LEAST(s.end_time, b.end_time) - GREATEST(s.start_time, b.start_time)) / s.seconds AS energy_wh
    FROM buckets AS b JOIN samples AS s ON s.end_time > b.start_time AND s.start_time < b.end_time
), ordered AS (
    SELECT *, MAX(end_time) OVER (PARTITION BY bucket_start ORDER BY start_time, end_time, id
                                 ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS previous_end
    FROM clipped
), totals AS (
    SELECT bucket_start, SUM(energy_wh)::double precision AS energy_wh,
           COUNT(*) AS sample_count, MIN(start_time) AS coverage_start, MAX(end_time) AS coverage_end,
           SUM(GREATEST(0, EXTRACT(EPOCH FROM end_time - GREATEST(start_time, COALESCE(previous_end, start_time)))))::double precision AS covered_seconds,
           MAX(seconds) AS largest_sample_interval_seconds,
           BOOL_OR(seconds > $5) AS has_excessive_gap,
           BOOL_OR(previous_end > start_time) AS has_overlapping_samples
    FROM ordered GROUP BY bucket_start
)
SELECT b.start_time, b.end_time, t.energy_wh,
       COALESCE(t.sample_count, 0) AS sample_count, t.coverage_start, t.coverage_end,
       COALESCE(t.covered_seconds, 0)::double precision AS covered_seconds,
       EXTRACT(EPOCH FROM b.end_time - b.start_time)::double precision AS requested_seconds,
       t.largest_sample_interval_seconds,
       COALESCE(t.has_excessive_gap, FALSE) AS has_excessive_gap,
       COALESCE(t.has_overlapping_samples, FALSE) AS has_overlapping_samples
FROM buckets AS b LEFT JOIN totals AS t ON t.bucket_start = b.start_time
ORDER BY b.start_time;
