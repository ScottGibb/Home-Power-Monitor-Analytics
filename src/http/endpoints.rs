//! REST paths and handlers. MCP tools refer to these paths when dispatching.
use super::{cost, energy, get, relay};
use axum::{Router, routing::get as route_get};

pub(super) mod paths {
    pub(in crate::http) const DEVICES: &str = "/devices";
    pub(in crate::http) const DEVICE: &str = "/devices/{id}";
    pub(in crate::http) const COVERAGE: &str = "/devices/{id}/coverage";
    pub(in crate::http) const GAPS: &str = "/devices/{id}/gaps";
    pub(in crate::http) const LATEST_READING: &str = "/devices/{id}/readings/latest";
    pub(in crate::http) const READINGS: &str = "/devices/{id}/readings";
    pub(in crate::http) const POWER_SUMMARY: &str = "/devices/{id}/power/summary";
    pub(in crate::http) const POWER_SERIES: &str = "/devices/{id}/power/series";
    pub(in crate::http) const ENERGY: &str = "/devices/{id}/energy";
    pub(in crate::http) const ENERGY_SERIES: &str = "/devices/{id}/energy/series";
    pub(in crate::http) const ENERGY_DAILY: &str = "/devices/{id}/energy/daily";
    pub(in crate::http) const ENERGY_MONTHLY: &str = "/devices/{id}/energy/monthly";
    pub(in crate::http) const ENERGY_YEARLY: &str = "/devices/{id}/energy/yearly";
    pub(in crate::http) const ENERGY_LIFETIME: &str = "/devices/{id}/energy/lifetime";
    pub(in crate::http) const ENERGY_COMPARE: &str = "/devices/{id}/energy/compare";
    pub(in crate::http) const COST: &str = "/devices/{id}/cost";
    pub(in crate::http) const VERSION: &str = "/version";
    pub(in crate::http) const LIVE_POWER: &str = "/api/v1/power/instant";
    pub(in crate::http) const AVERAGE_POWER: &str = "/api/v1/power/average";
    pub(in crate::http) const LIVE_ENERGY_TODAY: &str = "/api/v1/energy/today";
    pub(in crate::http) const LIVE_ENERGY_LIFETIME: &str = "/api/v1/energy/lifetime";
    pub(in crate::http) const LIVE_COST_TODAY: &str = "/api/v1/cost/today";
    pub(in crate::http) const DISPLAY: &str = "/api/v1/display";
    pub(in crate::http) const MONITOR_VERSION: &str = "/api/v1/version";
}

pub(super) fn router(relay: relay::MonitorRelay) -> Router {
    Router::new()
        .route("/ready", route_get(get::ready))
        .route("/health", route_get(get::health))
        .route(paths::DEVICES, route_get(get::all_devices))
        .route(paths::DEVICE, route_get(get::device))
        .route(paths::COVERAGE, route_get(get::coverage))
        .route(paths::GAPS, route_get(get::gaps))
        .route(paths::LATEST_READING, route_get(get::latest_reading))
        .route(paths::READINGS, route_get(get::readings))
        .route(paths::POWER_SUMMARY, route_get(get::power_summary))
        .route(paths::POWER_SERIES, route_get(get::power_series))
        .route(paths::ENERGY, route_get(get::energy_for_period))
        .route(paths::ENERGY_SERIES, route_get(energy::series))
        .route(paths::ENERGY_DAILY, route_get(energy::daily))
        .route(paths::ENERGY_MONTHLY, route_get(energy::monthly))
        .route(paths::ENERGY_YEARLY, route_get(energy::yearly))
        .route(paths::ENERGY_LIFETIME, route_get(energy::lifetime))
        .route(paths::ENERGY_COMPARE, route_get(energy::compare))
        .route(paths::COST, route_get(cost::for_period))
        .route(paths::VERSION, route_get(get::version))
        .merge(relay::router(relay))
}

pub(super) fn relay_routes(relay: relay::MonitorRelay) -> Router {
    let handler = route_get(relay::forward).with_state(relay);
    Router::new()
        .route(paths::LIVE_POWER, handler.clone())
        .route(paths::AVERAGE_POWER, handler.clone())
        .route(paths::LIVE_ENERGY_TODAY, handler.clone())
        .route(paths::LIVE_ENERGY_LIFETIME, handler.clone())
        .route(paths::LIVE_COST_TODAY, handler.clone())
        .route(paths::DISPLAY, handler.clone())
        .route(paths::MONITOR_VERSION, handler)
}
