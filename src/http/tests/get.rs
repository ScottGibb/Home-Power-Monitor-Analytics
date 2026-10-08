use crate::database::types::{
    CoverageResponse, GapResponse, PowerBucketResponse, PowerSummaryResponse, ReadingResponse,
};
use chrono::{DateTime, Utc};

#[tokio::test]
#[ignore = "requires the configured PostgreSQL database; uses a temporary table only"]
async fn coverage_and_gaps_handle_boundaries_duplicates_and_empty_devices() {
    crate::load_env();
    let pool = crate::database::initialise_database(crate::database::get_database_config())
        .await
        .expect("database connection");
    let mut transaction = pool.begin().await.expect("transaction");
    sqlx::query("CREATE TEMP TABLE raw_readings (device_id bigint, measured_at timestamptz, id bigserial, voltage real DEFAULT 230, current real DEFAULT 1, power_factor real DEFAULT 1, active_power real DEFAULT 100) ON COMMIT DROP")
            .execute(&mut *transaction).await.expect("temporary readings table");
    sqlx::query("INSERT INTO raw_readings (device_id, measured_at) VALUES (1, to_timestamp(10)), (1, to_timestamp(10)), (1, to_timestamp(20)), (1, to_timestamp(50)), (2, to_timestamp(5))")
            .execute(&mut *transaction).await.expect("fixture readings");
    let coverage =
        sqlx::query_as::<_, CoverageResponse>(include_str!("../../queries/get_coverage.sql"))
            .bind(1_i64)
            .fetch_one(&mut *transaction)
            .await
            .expect("coverage");
    assert_eq!(coverage.reading_count, 4);
    assert_eq!(coverage.earliest_reading, DateTime::from_timestamp(10, 0));
    assert_eq!(coverage.latest_reading, DateTime::from_timestamp(50, 0));
    let start: DateTime<Utc> = DateTime::from_timestamp(0, 0).expect("start");
    let end: DateTime<Utc> = DateTime::from_timestamp(60, 0).expect("end");
    let gaps = sqlx::query_as::<_, GapResponse>(include_str!("../../queries/get_gaps.sql"))
        .bind(1_i64)
        .bind(start)
        .bind(end)
        .bind(10_f64)
        .fetch_all(&mut *transaction)
        .await
        .expect("gaps");
    assert_eq!(
        gaps.iter()
            .map(|gap| gap.duration_seconds)
            .collect::<Vec<_>>(),
        vec![10.0, 10.0, 30.0, 10.0]
    );
    assert_eq!(gaps[0].start_time, start);
    assert_eq!(gaps[3].end_time, end);
    let empty =
        sqlx::query_as::<_, CoverageResponse>(include_str!("../../queries/get_coverage.sql"))
            .bind(3_i64)
            .fetch_one(&mut *transaction)
            .await
            .expect("empty coverage");
    assert_eq!(empty.reading_count, 0);
    assert!(empty.earliest_reading.is_none() && empty.latest_reading.is_none());
    let empty_gaps = sqlx::query_as::<_, GapResponse>(include_str!("../../queries/get_gaps.sql"))
        .bind(3_i64)
        .bind(start)
        .bind(end)
        .bind(10_f64)
        .fetch_all(&mut *transaction)
        .await
        .expect("empty gaps");
    assert_eq!(empty_gaps.len(), 1);
    assert_eq!(empty_gaps[0].duration_seconds, 60.0);
    let latest =
        sqlx::query_as::<_, ReadingResponse>(include_str!("../../queries/get_latest_reading.sql"))
            .bind(1_i64)
            .fetch_one(&mut *transaction)
            .await
            .expect("latest");
    assert_eq!(
        latest.measured_at,
        DateTime::from_timestamp(50, 0).expect("timestamp")
    );
    let page = sqlx::query_as::<_, ReadingResponse>(include_str!("../../queries/get_readings.sql"))
        .bind(1_i64)
        .bind(start)
        .bind(end)
        .bind(2_i64)
        .bind(1_i64)
        .fetch_all(&mut *transaction)
        .await
        .expect("readings page");
    assert_eq!(page.len(), 2);
    assert_eq!(page[0].id, 2);
    assert_eq!(page[1].id, 3);
    let summary = sqlx::query_as::<_, PowerSummaryResponse>(include_str!(
        "../../queries/get_power_summary.sql"
    ))
    .bind(1_i64)
    .bind(start)
    .bind(end)
    .fetch_one(&mut *transaction)
    .await
    .expect("summary");
    assert_eq!(summary.sample_count, 4);
    assert_eq!(summary.average_power_w, Some(100.0));
    let series = sqlx::query_as::<_, PowerBucketResponse>(include_str!(
        "../../queries/get_power_series.sql"
    ))
    .bind(1_i64)
    .bind(start)
    .bind(end)
    .bind(15_f64)
    .fetch_all(&mut *transaction)
    .await
    .expect("series");
    assert_eq!(
        series.iter().map(|b| b.sample_count).collect::<Vec<_>>(),
        vec![2, 1, 0, 1]
    );
    assert_eq!(series[2].average_power_w, None);
    transaction.rollback().await.expect("rollback");
}
