WITH timestamps AS (
    SELECT measured_at FROM raw_readings
    WHERE device_id = $1 AND measured_at >= $2 AND measured_at <= $3
    UNION SELECT $2::timestamptz
    UNION SELECT $3::timestamptz
), intervals AS (
    SELECT LAG(measured_at) OVER (ORDER BY measured_at) AS start_time,
           measured_at AS end_time
    FROM timestamps
)
SELECT start_time, end_time,
       EXTRACT(EPOCH FROM end_time - start_time)::double precision AS duration_seconds
FROM intervals
WHERE EXTRACT(EPOCH FROM end_time - start_time) >= $4
ORDER BY start_time;
