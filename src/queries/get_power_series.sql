WITH buckets AS (
    SELECT generate_series($2::timestamptz, $3::timestamptz,
                           make_interval(secs => $4::double precision)) AS start_time
)
SELECT b.start_time,
       LEAST(b.start_time + make_interval(secs => $4::double precision), $3) AS end_time,
       COUNT(r.id) AS sample_count,
       MIN(r.active_power) AS minimum_power_w,
       MAX(r.active_power) AS maximum_power_w,
       AVG(r.active_power)::double precision AS average_power_w
FROM buckets AS b
LEFT JOIN raw_readings AS r ON r.device_id = $1
    AND r.measured_at >= b.start_time
    AND r.measured_at < LEAST(b.start_time + make_interval(secs => $4::double precision), $3)
WHERE b.start_time < $3
GROUP BY b.start_time
ORDER BY b.start_time;
