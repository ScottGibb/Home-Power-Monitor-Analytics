SELECT id, measured_at, voltage, current, power_factor, active_power
FROM raw_readings
WHERE device_id = $1
ORDER BY measured_at DESC, id DESC
LIMIT 1;
