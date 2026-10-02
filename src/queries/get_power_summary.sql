SELECT COUNT(*) AS sample_count,
       MIN(active_power) AS minimum_power_w,
       MAX(active_power) AS maximum_power_w,
       AVG(active_power)::double precision AS average_power_w,
       MIN(measured_at) AS coverage_start,
       MAX(measured_at) AS coverage_end
FROM raw_readings
WHERE device_id = $1 AND measured_at >= $2 AND measured_at < $3;
