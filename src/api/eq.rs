use crate::device::models::FilterPacket;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct BoolResponse {
    value: bool,
}

#[derive(Deserialize)]
struct SetBypassRequest {
    enabled: bool,
}

#[derive(Deserialize)]
struct BypassQuery {
    bypass: Option<bool>,
}

#[derive(Deserialize)]
struct SetAllEqRequest {
    params: Vec<FilterPacket>,
    preamps: std::collections::HashMap<u8, f32>,
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/eq/{channel}/{band}", get(get_eq_param))
        .route("/eq", post(set_eq_param))
        .route("/eq/all", get(get_all_eq).post(set_all_eq))
        .route("/eq/bypass", get(get_bypass).post(set_bypass))
}

async fn get_eq_param(
    State(state): State<crate::AppState>,
    Path((channel, band)): Path<(u8, u8)>,
    Query(query): Query<BypassQuery>,
) -> Result<Json<FilterPacket>, StatusCode> {
    if !query.bypass.unwrap_or(false) {
        if let Some(packet) = state.eq_cache.get_filter(channel, band) {
            return Ok(Json(packet));
        }
    }

    let packet = state
        .dspi
        .with_client(|c| c.get_eq_param(channel, band))
        .await
        .map_err(super::usb_error_status)?;
    Ok(Json(packet))
}

async fn set_eq_param(
    State(state): State<crate::AppState>,
    Json(packet): Json<FilterPacket>,
) -> Result<StatusCode, StatusCode> {
    state
        .dspi
        .with_client(|c| c.set_eq_param(&packet))
        .await
        .map_err(super::usb_error_status)?;

    state.eq_cache.set_filter(packet);
    Ok(StatusCode::NO_CONTENT)
}

async fn get_all_eq(
    State(state): State<crate::AppState>,
    Query(query): Query<BypassQuery>,
) -> Result<Json<Vec<FilterPacket>>, StatusCode> {
    if !query.bypass.unwrap_or(false) {
        return Ok(Json(state.eq_cache.get_all_filters()));
    }

    let mut all_params = Vec::new();

    for channel in 0..=10 {
        for band in 0..=9 {
            let res = state
                .dspi
                .with_client(|c| c.get_eq_param(channel, band))
                .await;

            match res {
                Ok(packet) => all_params.push(packet),
                Err(rusb::Error::NoDevice) => return Err(StatusCode::SERVICE_UNAVAILABLE),
                Err(e) => {
                    tracing::error!("Failed to read channel {channel} band {band}: {e}");
                }
            }
        }
    }

    Ok(Json(all_params))
}

async fn set_all_eq(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetAllEqRequest>,
) -> Result<Json<Vec<FilterPacket>>, StatusCode> {
    for packet in &payload.params {
        state
            .dspi
            .with_client(|c| c.set_eq_param(packet))
            .await
            .map_err(super::usb_error_status)?;

        state.eq_cache.set_filter(*packet);
    }

    for (channel, gain) in payload.preamps {
        state
            .dspi
            .with_client(move |c| c.set_preamp_ch(channel, gain))
            .await
            .map_err(super::usb_error_status)?;

        state.eq_cache.set_preamp(channel, gain);
    }

    get_all_eq(
        State(state),
        Query(BypassQuery {
            bypass: Some(false),
        }),
    )
    .await
}

async fn get_bypass(
    State(state): State<crate::AppState>,
) -> Result<Json<BoolResponse>, StatusCode> {
    let value = state
        .dspi
        .with_client(|c| c.get_bypass())
        .await
        .map_err(super::usb_error_status)?;
    Ok(Json(BoolResponse { value }))
}

async fn set_bypass(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetBypassRequest>,
) -> Result<StatusCode, StatusCode> {
    state
        .dspi
        .with_client(|c| c.set_bypass(payload.enabled))
        .await
        .map_err(super::usb_error_status)?;
    Ok(StatusCode::NO_CONTENT)
}
