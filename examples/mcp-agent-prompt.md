# MCP agent prompt

Connect your AI agent's MCP client to the analytics server before using this
prompt. Adjust the example device, dates and rates for your data.

```text
Use the connected Home Power Monitor Analytics MCP server to analyse device 1
for 4 October 2026 in UTC. Discover the available tools and read their input
schemas first. List the devices and confirm device 1 exists; if it does not,
ask me which device to use.

Use start_time 2026-10-04T00:00:00Z and end_time 2026-10-05T00:00:00Z.
Get the daily energy total and an energy series with bucket_seconds 3600.
Compare energy with the previous day using comparison "previous_period".

Calculate the cost using my tariff of GBP 0.25 per kWh and standing charge of
GBP 0.50 per day. Pass tariff_gbp_per_kwh as "0.25" and
standing_charge_gbp_per_day as "0.50". Use calculate_cost for these supplied
rates; the live monitor's cost tool uses its own configuration.

Also retrieve the current live power reading. If the monitor relay is
unavailable, say so and continue with the stored analytics.

Summarise total energy in kWh, hourly usage, the previous-day comparison,
consumption charge, standing charge, total cost in GBP, and live power in W.
Check complete and the coverage/gap metadata. Flag incomplete or missing data,
leave missing totals unknown, and do not present partial readings as a full
measurement. Explain that standing charge applies to each UTC calendar day
touched. Report tool errors clearly and do not invent readings or rates.
```
