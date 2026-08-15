SELECT
    id,
    name,
    location,
    created_at,
    updated_at
FROM
    devices
WHERE
    id = $ 1