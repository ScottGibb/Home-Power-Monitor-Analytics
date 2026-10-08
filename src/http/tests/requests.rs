use super::*;

#[test]
fn rejects_invalid_periods_and_thresholds() {
    let start_time = DateTime::from_timestamp(0, 0).expect("valid timestamp");
    let end_time = DateTime::from_timestamp(60, 0).expect("valid timestamp");
    for minimum_gap_seconds in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            GapsQuery {
                start_time,
                end_time,
                minimum_gap_seconds
            }
            .validate()
            .is_err()
        );
    }
    assert!(
        GapsQuery {
            start_time,
            end_time: start_time,
            minimum_gap_seconds: 1.0
        }
        .validate()
        .is_err()
    );
    assert!(
        GapsQuery {
            start_time,
            end_time,
            minimum_gap_seconds: 1.0
        }
        .validate()
        .is_ok()
    );
}
