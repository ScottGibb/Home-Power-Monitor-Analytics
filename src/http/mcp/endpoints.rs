//! MCP tool registration and typed argument decoding for the REST API.
//! Input schemas and argument decoding come from the existing REST request types.
use super::super::{
    endpoints::paths,
    types::{
        CompareEnergyQuery, CostQuery, DailyEnergyQuery, EnergyPeriodQuery, EnergySeriesQuery,
        GapsQuery, LifetimeEnergyQuery, MonthlyEnergyQuery, PowerQuery, PowerSeriesQuery,
        ReadingsQuery, YearlyEnergyQuery,
    },
};
use rmcp::{
    ErrorData as McpError,
    model::{Tool, ToolAnnotations},
};
use schemars::{JsonSchema, generate::SchemaSettings};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

pub(super) struct Endpoint {
    pub(super) path: &'static str,
    pub(super) tool: Tool,
    encode: fn(&str, Value) -> Result<String, McpError>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeviceQuery<Q> {
    device_id: i64,
    #[serde(flatten)]
    query: Q,
}

impl Endpoint {
    fn new<A: JsonSchema>(
        name: &'static str,
        path: &'static str,
        description: &'static str,
        encode: fn(&str, Value) -> Result<String, McpError>,
    ) -> Self {
        let schema = SchemaSettings::default()
            .for_deserialize()
            .into_generator()
            .into_root_schema_for::<A>();
        let tool = Tool::new(
            name,
            description,
            schema.as_object().expect("request object schema").clone(),
        )
        .with_annotations(
            ToolAnnotations::new()
                .read_only(true)
                .destructive(false)
                .idempotent(true),
        );
        Self { path, tool, encode }
    }

    fn device<Q: JsonSchema + DeserializeOwned + Serialize>(
        name: &'static str,
        path: &'static str,
        description: &'static str,
    ) -> Self {
        Self::new::<DeviceQuery<Q>>(name, path, description, |path, arguments| {
            let request: DeviceQuery<Q> =
                serde_json::from_value(arguments).map_err(invalid_arguments)?;
            let query = serde_urlencoded::to_string(request.query).map_err(invalid_arguments)?;
            let path = path.replace("{id}", &request.device_id.to_string());
            Ok(if query.is_empty() {
                path
            } else {
                format!("{path}?{query}")
            })
        })
    }

    fn plain(name: &'static str, path: &'static str, description: &'static str) -> Self {
        Self::new::<Empty>(name, path, description, |path, arguments| {
            let _: Empty = serde_json::from_value(arguments).map_err(invalid_arguments)?;
            Ok(path.to_owned())
        })
    }

    pub(super) fn uri(&self, arguments: Value) -> Result<String, McpError> {
        (self.encode)(self.path, arguments)
    }
}

fn invalid_arguments(error: impl std::fmt::Display) -> McpError {
    McpError::invalid_params(format!("Invalid tool arguments: {error}"), None)
}

fn stored() -> Vec<Endpoint> {
    vec![
        Endpoint::plain("list_devices", paths::DEVICES, "List stored devices"),
        Endpoint::device::<Empty>("get_device", paths::DEVICE, "Get a stored device"),
        Endpoint::device::<Empty>("get_coverage", paths::COVERAGE, "Get reading coverage"),
        Endpoint::device::<GapsQuery>(
            "get_gaps",
            paths::GAPS,
            "Find reading gaps in a half-open UTC period",
        ),
        Endpoint::device::<Empty>(
            "get_latest_reading",
            paths::LATEST_READING,
            "Get the latest stored reading",
        ),
        Endpoint::device::<ReadingsQuery>(
            "get_readings",
            paths::READINGS,
            "Get paginated stored readings",
        ),
        Endpoint::device::<PowerQuery>(
            "get_power_summary",
            paths::POWER_SUMMARY,
            "Summarize stored power",
        ),
        Endpoint::device::<PowerSeriesQuery>(
            "get_power_series",
            paths::POWER_SERIES,
            "Bucket stored power; respects HTTP_MAX_SERIES_BUCKETS",
        ),
        Endpoint::device::<EnergyPeriodQuery>(
            "get_energy",
            paths::ENERGY,
            "Get energy for a period; rejects incomplete coverage",
        ),
        Endpoint::device::<EnergySeriesQuery>(
            "get_energy_series",
            paths::ENERGY_SERIES,
            "Bucket energy with coverage metadata; respects HTTP_MAX_SERIES_BUCKETS",
        ),
        Endpoint::device::<DailyEnergyQuery>(
            "get_energy_daily",
            paths::ENERGY_DAILY,
            "Get energy for a UTC calendar day",
        ),
        Endpoint::device::<MonthlyEnergyQuery>(
            "get_energy_monthly",
            paths::ENERGY_MONTHLY,
            "Get energy for a UTC calendar month",
        ),
        Endpoint::device::<YearlyEnergyQuery>(
            "get_energy_yearly",
            paths::ENERGY_YEARLY,
            "Get energy for a UTC calendar year",
        ),
        Endpoint::device::<LifetimeEnergyQuery>(
            "get_energy_lifetime",
            paths::ENERGY_LIFETIME,
            "Get lifetime stored energy with coverage metadata",
        ),
        Endpoint::device::<CompareEnergyQuery>(
            "compare_energy",
            paths::ENERGY_COMPARE,
            "Compare energy with the previous period",
        ),
        Endpoint::device::<CostQuery>(
            "calculate_cost",
            paths::COST,
            "Calculate GBP cost from supplied decimal rates. Standing charge applies to each UTC calendar day touched; inspect energy.complete before relying on totals",
        ),
        Endpoint::plain("get_version", paths::VERSION, "Get analytics build version"),
    ]
}

fn relay_endpoints() -> Vec<Endpoint> {
    vec![
        Endpoint::plain(
            "get_live_power",
            paths::LIVE_POWER,
            "Relay instantaneous power from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_average_power",
            paths::AVERAGE_POWER,
            "Relay average power from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_live_energy_today",
            paths::LIVE_ENERGY_TODAY,
            "Relay today energy from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_live_energy_lifetime",
            paths::LIVE_ENERGY_LIFETIME,
            "Relay lifetime energy from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_live_cost_today",
            paths::LIVE_COST_TODAY,
            "Relay today cost using the upstream monitor configuration from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_display",
            paths::DISPLAY,
            "Relay display state from MONITOR_BASE_URL",
        ),
        Endpoint::plain(
            "get_monitor_version",
            paths::MONITOR_VERSION,
            "Relay monitor version from MONITOR_BASE_URL",
        ),
    ]
}

pub(super) fn all() -> Vec<Endpoint> {
    let mut endpoints = stored();
    endpoints.extend(relay_endpoints());
    endpoints
}
