use axum::{
    Extension, Json,
    extract::{
        Path, Query,
        rejection::{PathRejection, QueryRejection},
    },
};
use rust_decimal::{Decimal, RoundingStrategy, prelude::FromPrimitive};

use super::{
    energy,
    error::{ApiError, ApiResult},
    get,
    types::{CostQuery, CostResponse, EnergyAnalyticsResponse},
};
use crate::database::DataBaseClient;

fn overflow() -> ApiError {
    ApiError::InvalidRequest("cost calculation exceeds the supported numeric range".into())
}

fn rounded(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn calculate(query: &CostQuery, energy: EnergyAnalyticsResponse) -> ApiResult<CostResponse> {
    let chargeable_days = query.chargeable_days()?;
    let standing = rounded(
        query
            .standing_charge_gbp_per_day
            .checked_mul(Decimal::from(chargeable_days))
            .ok_or_else(overflow)?,
    );
    let consumption = energy
        .energy_wh
        .map(|wh| {
            Decimal::from_f64(wh)
                .ok_or_else(overflow)?
                .checked_div(Decimal::from(1000))
                .ok_or_else(overflow)?
                .checked_mul(query.tariff_gbp_per_kwh)
                .map(rounded)
                .ok_or_else(overflow)
        })
        .transpose()?;
    let total = consumption
        .map(|consumption| consumption.checked_add(standing).ok_or_else(overflow))
        .transpose()?;
    Ok(CostResponse {
        currency: "GBP".into(),
        tariff_gbp_per_kwh: query.tariff_gbp_per_kwh,
        standing_charge_gbp_per_day: query.standing_charge_gbp_per_day,
        chargeable_days,
        consumption_charge_gbp: consumption.map(|value| format!("{value:.2}")),
        standing_charge_gbp: format!("{standing:.2}"),
        total_cost_gbp: total.map(|value| format!("{value:.2}")),
        energy,
    })
}

pub(super) async fn for_period(
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<CostQuery>, QueryRejection>,
    Extension(pool): Extension<DataBaseClient>,
) -> ApiResult<Json<CostResponse>> {
    let Path(id) = path?;
    let Query(query) = query?;
    query.validate()?;
    let _ = get::device(Ok(Path(id)), Extension(pool.clone())).await?;
    let energy = energy::summary(
        &pool,
        id,
        query.start_time,
        query.end_time,
        query.max_gap_seconds,
    )
    .await?;
    Ok(Json(calculate(&query, energy)?))
}

#[cfg(test)]
#[path = "tests/cost.rs"]
mod tests;
