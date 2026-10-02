SELECT id, measured_at, voltage, current, power_factor, active_power
FROM raw_readings
WHERE device_id = $1 AND measured_at >= $2 AND measured_at < $3
ORDER BY measured_at, id
LIMIT $4 OFFSET $5;
