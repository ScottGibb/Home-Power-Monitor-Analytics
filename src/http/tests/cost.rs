use super::*;

fn query(start: &str, end: &str) -> CostQuery {
    CostQuery {
        start_time: start.parse().expect("start"),
        end_time: end.parse().expect("end"),
        tariff_gbp_per_kwh: "0.30".parse().expect("tariff"),
        standing_charge_gbp_per_day: "0.60".parse().expect("standing charge"),
        max_gap_seconds: 60,
    }
}

fn energy(wh: Option<f64>) -> EnergyAnalyticsResponse {
    EnergyAnalyticsResponse {
        start_time: None,
        end_time: None,
        energy_wh: wh,
        sample_count: 0,
        coverage_start: None,
        coverage_end: None,
        covered_seconds: 0.0,
        requested_seconds: 0.0,
        largest_sample_interval_seconds: None,
        maximum_gap_seconds: 60,
        has_excessive_gap: false,
        has_overlapping_samples: false,
        complete: false,
    }
}

#[test]
fn standing_charge_counts_utc_days_and_excludes_end_midnight() {
    for (start, end, days) in [
        ("2026-10-03T12:00:00Z", "2026-10-03T12:01:00Z", 1),
        ("2026-10-03T23:59:00Z", "2026-10-04T00:01:00Z", 2),
        ("2026-10-03T12:00:00Z", "2026-10-04T00:00:00Z", 1),
        ("2026-10-03T00:00:00Z", "2026-10-05T00:00:00Z", 2),
        ("2026-10-03T23:59:59.999999999Z", "2026-10-04T00:00:00Z", 1),
    ] {
        assert_eq!(query(start, end).chargeable_days().expect("days"), days);
    }
}

#[test]
fn separates_charges_preserves_missing_data_and_rounds_to_pennies() {
    let mut query = query("2026-10-03T23:59:00Z", "2026-10-04T00:01:00Z");
    let result = calculate(&query, energy(Some(2500.0))).expect("cost");
    assert_eq!(result.consumption_charge_gbp.as_deref(), Some("0.75"));
    assert_eq!(result.standing_charge_gbp, "1.20");
    assert_eq!(result.total_cost_gbp.as_deref(), Some("1.95"));
    assert!(!result.energy.complete);
    let result = calculate(&query, energy(None)).expect("missing energy");
    assert!(result.consumption_charge_gbp.is_none() && result.total_cost_gbp.is_none());
    assert_eq!(result.standing_charge_gbp, "1.20");
    query.tariff_gbp_per_kwh = "0.005".parse().expect("tariff");
    assert_eq!(
        calculate(&query, energy(Some(1000.0)))
            .expect("rounded")
            .consumption_charge_gbp
            .as_deref(),
        Some("0.01")
    );
    query.tariff_gbp_per_kwh = Decimal::MAX;
    assert!(calculate(&query, energy(Some(2000.0))).is_err());
}

#[test]
fn validates_rates_and_periods() {
    let mut query = query("2026-10-03T12:00:00Z", "2026-10-04T12:00:00Z");
    query.tariff_gbp_per_kwh = Decimal::ZERO;
    query.standing_charge_gbp_per_day = Decimal::ZERO;
    assert!(query.validate().is_ok());
    query.tariff_gbp_per_kwh = Decimal::NEGATIVE_ONE;
    assert!(query.validate().is_err());
    query.tariff_gbp_per_kwh = Decimal::ZERO;
    query.standing_charge_gbp_per_day = Decimal::NEGATIVE_ONE;
    assert!(query.validate().is_err());
    query.standing_charge_gbp_per_day = Decimal::ZERO;
    query.end_time = query.start_time;
    assert!(query.validate().is_err());
}
#[tokio::test]
async fn rejects_missing_malformed_and_negative_rates_before_database_access() {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/unused")
        .expect("pool");
    let app = super::super::app_router(
        pool,
        super::super::relay::MonitorRelay::new(None).expect("relay"),
        std::num::NonZeroU32::new(10000).expect("bucket limit"),
    );
    let base = "/devices/1/cost?start_time=2026-10-03T00:00:00Z&end_time=2026-10-04T00:00:00Z";
    for rates in [
        "",
        "&tariff_gbp_per_kwh=0.30",
        "&standing_charge_gbp_per_day=0.60",
        "&tariff_gbp_per_kwh=-0.30&standing_charge_gbp_per_day=0.60",
        "&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=-0.60",
        "&tariff_gbp_per_kwh=NaN&standing_charge_gbp_per_day=0.60",
        "&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=0.60&max_gap_seconds=0",
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("{base}{rates}"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{rates}");
        let body = to_bytes(response.into_body(), 4096).await.expect("body");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        assert_eq!(json["error"]["code"], "invalid_request");
    }
}
