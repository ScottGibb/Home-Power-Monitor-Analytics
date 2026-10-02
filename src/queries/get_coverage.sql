SELECT MIN(measured_at) AS earliest_reading,
       MAX(measured_at) AS latest_reading,
       COUNT(*) AS reading_count
FROM raw_readings
WHERE device_id = $1;
