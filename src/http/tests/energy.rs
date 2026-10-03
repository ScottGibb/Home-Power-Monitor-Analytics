use super::*;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[test]
fn calendar_periods_handle_leap_years_and_invalid_values() {
    let (start, end) = month_period(2024, 2).expect("leap month");
    assert_eq!((end - start).num_days(), 29);
    assert!(month_period(2024, 0).is_err());
    assert!(month_period(2024, 13).is_err());
    assert!(month_period(i32::MAX, 1).is_err());
}

async fn json_request(app: axum::Router, path: &str) -> (StatusCode, serde_json::Value) {
    let response = app
        .oneshot(
            Request::builder()
                .uri(path)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let body = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    (status, serde_json::from_slice(&body).expect("JSON"))
}

#[tokio::test]
async fn invalid_energy_requests_use_structured_errors() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/unused")
        .expect("pool");
    let app = super::super::app_router(
        pool,
        super::super::relay::MonitorRelay::new(None).expect("relay"),
        std::num::NonZeroU32::new(10000).expect("bucket limit"),
    );
    for path in [
        "/devices/1/energy/series?start_time=1970-01-01T00:00:00Z&end_time=1970-01-02T00:00:00Z&bucket_seconds=0",
        "/devices/1/energy/series?start_time=1970-01-01T00:00:00Z&end_time=1970-01-02T00:00:00Z&bucket_seconds=1",
        "/devices/1/energy/daily?date=2026-02-30",
        "/devices/1/energy/monthly?year=2026&month=13",
        "/devices/1/energy/yearly?year=2147483647",
        "/devices/1/energy/lifetime?max_gap_seconds=0",
        "/devices/1/energy/compare?start_time=1970-01-01T00:01:00Z&end_time=1970-01-01T00:00:00Z&comparison=previous_period",
        "/devices/1/energy/compare?start_time=1970-01-01T00:00:00Z&end_time=1970-01-01T00:01:00Z&comparison=unknown",
    ] {
        let (status, body) = json_request(app.clone(), path).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(body["error"]["code"], "invalid_request", "{path}");
    }
}

#[tokio::test]
#[ignore = "requires configured PostgreSQL; uses temporary tables on a dedicated connection"]
async fn energy_analytics_fixture() {
    crate::load_env();
    let config = crate::database::get_database_config();
    let options = sqlx::postgres::PgConnectOptions::new()
        .host(&config.ip_address)
        .port(config.port)
        .database(&config.database_name)
        .username(&config.username)
        .password(&config.password);
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("test database");
    sqlx::raw_sql("CREATE TEMP TABLE devices (id bigint, name text NOT NULL, location text, created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now());
            INSERT INTO devices (id, name) VALUES (1, 'complete'), (2, 'gap'), (3, 'overlap'), (4, 'empty'), (5, 'zero');
            CREATE TEMP TABLE raw_readings (id bigint, measured_at timestamptz);
            INSERT INTO raw_readings VALUES (1, to_timestamp(0)), (2, to_timestamp(20)), (3, to_timestamp(40)), (4, to_timestamp(60));
            CREATE TEMP TABLE energy_samples (id bigint, device_id bigint, start_raw_reading_id bigint, end_raw_reading_id bigint, duration_seconds double precision, energy_wh real);
            INSERT INTO energy_samples VALUES (1, 1, 1, 2, 20, 20), (2, 1, 2, 4, 40, 80),
            (3, 2, 1, 2, 20, 20), (4, 2, 3, 4, 20, 40),
            (5, 3, 1, 3, 40, 40), (6, 3, 2, 4, 40, 40),
            (7, 5, 1, 2, 20, 0), (8, 5, 2, 3, 20, 20), (9, 1, 1, 1, 0, 999);")
            .execute(&pool).await.expect("temporary fixture");
    let time = |seconds| DateTime::from_timestamp(seconds, 0).expect("time");
    let total = summary(&pool, 1, time(10), time(50), 60)
        .await
        .expect("clipped total");
    assert_eq!(total.energy_wh, Some(70.0));
    assert_eq!(total.covered_seconds, 40.0);
    assert!(total.complete);
    let series = calculate(&pool, 1, time(10), time(65), Some(20.0), 60)
        .await
        .expect("series");
    assert_eq!(
        series.iter().map(|b| b.energy_wh).collect::<Vec<_>>(),
        vec![Some(30.0), Some(40.0), Some(20.0)]
    );
    assert_eq!(series[2].requested_seconds, 15.0);
    assert!(!series[2].complete);
    assert_eq!(
        series
            .iter()
            .map(|b| b.energy_wh.unwrap_or(0.0))
            .sum::<f64>(),
        90.0
    );
    let gap = summary(&pool, 2, time(0), time(60), 60).await.expect("gap");
    assert_eq!(gap.covered_seconds, 40.0);
    assert!(!gap.complete);
    let excessive = summary(&pool, 1, time(0), time(60), 30)
        .await
        .expect("excessive gap");
    assert!(excessive.has_excessive_gap && !excessive.complete);
    let overlap = summary(&pool, 3, time(0), time(60), 60)
        .await
        .expect("overlap");
    assert_eq!(overlap.covered_seconds, 60.0);
    assert!(overlap.has_overlapping_samples && !overlap.complete);
    let empty = calculate(&pool, 1, time(60), time(90), Some(10.0), 60)
        .await
        .expect("empty buckets");
    assert_eq!(empty.len(), 3);
    assert!(
        empty
            .iter()
            .all(|b| b.energy_wh.is_none() && b.sample_count == 0 && !b.complete)
    );
    let app = super::super::app_router(
        pool.clone(),
        super::super::relay::MonitorRelay::new(None).expect("relay"),
        std::num::NonZeroU32::new(10000).expect("bucket limit"),
    );
    for path in [
        "daily?date=1970-01-01",
        "monthly?year=1970&month=1",
        "yearly?year=1970",
        "lifetime",
    ] {
        let (status, body) = json_request(app.clone(), &format!("/devices/1/energy/{path}")).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert_eq!(body["energy_wh"], 100.0);
        assert_eq!(body["complete"], path == "lifetime");
    }
    let (status, buckets) = json_request(app.clone(), "/devices/1/energy/series?start_time=1970-01-01T00:00:10Z&end_time=1970-01-01T00:01:05Z&bucket_seconds=20").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(buckets.as_array().expect("buckets").len(), 3);
    assert_eq!(buckets[0]["energy_wh"], 30.0);
    assert_eq!(buckets[2]["complete"], false);
    let (status, body) = json_request(app.clone(), "/devices/1/energy/compare?start_time=1970-01-01T00:00:20Z&end_time=1970-01-01T00:00:40Z&comparison=previous_period").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["difference_wh"], 20.0);
    assert_eq!(body["percentage_change"], 100.0);
    let (_, zero) = json_request(app.clone(), "/devices/5/energy/compare?start_time=1970-01-01T00:00:20Z&end_time=1970-01-01T00:00:40Z&comparison=previous_period").await;
    assert!(zero["percentage_change"].is_null());
    let (_, no_data) = json_request(app.clone(), "/devices/4/energy/lifetime").await;
    assert!(no_data["energy_wh"].is_null() && no_data["start_time"].is_null());

    let (status, cost) = json_request(app.clone(), "/devices/1/cost?start_time=1970-01-01T00:00:00Z&end_time=1970-01-01T00:01:00Z&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=0.60").await;
    assert_eq!(status, StatusCode::OK, "{cost}");
    assert_eq!(cost["consumption_charge_gbp"], "0.03");
    assert_eq!(cost["standing_charge_gbp"], "0.60");
    assert_eq!(cost["total_cost_gbp"], "0.63");
    assert_eq!(cost["energy"]["complete"], true);
    let (_, cost) = json_request(app.clone(), "/devices/1/cost?start_time=1970-01-01T00:00:00Z&end_time=1970-01-02T00:01:00Z&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=0.60").await;
    assert_eq!(cost["chargeable_days"], 2);
    assert_eq!(cost["total_cost_gbp"], "1.23");
    assert_eq!(cost["energy"]["complete"], false);
    let (_, cost) = json_request(app.clone(), "/devices/4/cost?start_time=1970-01-01T00:00:00Z&end_time=1970-01-02T00:00:00Z&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=0.60").await;
    assert!(cost["consumption_charge_gbp"].is_null() && cost["total_cost_gbp"].is_null());
    assert_eq!(cost["standing_charge_gbp"], "0.60");
    let (status, cost) = json_request(app.clone(), "/devices/99/cost?start_time=1970-01-01T00:00:00Z&end_time=1970-01-02T00:00:00Z&tariff_gbp_per_kwh=0.30&standing_charge_gbp_per_day=0.60").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(cost["error"]["code"], "device_not_found");
    let (status, missing) = json_request(app, "/devices/99/energy/lifetime").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing["error"]["code"], "device_not_found");
    pool.close().await;
}
