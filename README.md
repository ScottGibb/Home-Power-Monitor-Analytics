# Home Power Monitor Analytics

An HTTP analytics API for querying devices, power readings, energy usage, and
data quality from the Home Power Monitor PostgreSQL database.

## API roadmap

### Available endpoints

- [x] `GET /version`
- [x] `GET /devices`
- [x] `GET /devices/{device_id}`
- [x] `GET /devices/{device_id}/energy?start_time=&end_time=&max_gap_seconds=`

## Error responses

All API errors use a shared JSON envelope with a stable machine-readable code:

```json
{
  "error": {
    "code": "device_not_found",
    "message": "Device with ID 42 was not found",
    "details": {
      "device_id": 42
    }
  }
}
```

The `details` field is omitted when an error has no additional structured
information. Internal database errors are logged by the server and are not
included in responses.

### Data quality and coverage

- [x] Add `GET /health` to confirm the API process is running.
- [x] Add `GET /ready` to confirm the database is reachable.
- [ ] Add `GET /devices/{device_id}/coverage` to return the earliest and latest
      available readings.
- [ ] Add
      `GET /devices/{device_id}/gaps?start_time=&end_time=&minimum_gap_seconds=`
      to list missing-data periods.
- [x] Return structured JSON errors for invalid requests and incomplete data.
- [x] Return `404 Not Found` when an energy request references an unknown
      device.

### Power readings

- [ ] Add `GET /devices/{device_id}/readings/latest` for the latest voltage,
      current, power factor, and active power reading.
- [ ] Add `GET /devices/{device_id}/readings?start_time=&end_time=` for raw
      readings over a period.
- [ ] Add pagination or a maximum result limit to raw-reading endpoints.
- [ ] Add `GET /devices/{device_id}/power/summary?start_time=&end_time=` for
      minimum, maximum, and average power.
- [ ] Add
      `GET /devices/{device_id}/power/series?start_time=&end_time=&bucket_seconds=`
      for graph-ready power data.

### Energy analytics

- [ ] Add
      `GET /devices/{device_id}/energy/series?start_time=&end_time=&bucket_seconds=`
      for graph-ready energy totals.
- [ ] Add `GET /devices/{device_id}/energy/daily?date=`.
- [ ] Add `GET /devices/{device_id}/energy/monthly?year=&month=`.
- [ ] Add `GET /devices/{device_id}/energy/yearly?year=`.
- [ ] Add `GET /devices/{device_id}/energy/lifetime`.
- [ ] Add
      `GET /devices/{device_id}/energy/compare?start_time=&end_time=&comparison=`
      to compare usage with a preceding period.
- [ ] Include coverage and data-quality information in analytics responses.

### Cost analytics

- [ ] Define how tariffs and standing charges are supplied to the analytics
      API.
- [ ] Add `GET /devices/{device_id}/cost?start_time=&end_time=`.
- [ ] Keep standing charges separate from consumption charges.
- [ ] Add time-of-use tariff support if required.
