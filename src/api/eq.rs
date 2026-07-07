use crate::device::models::FilterPacket;
use axum::{
    Json, Router,
    extract::{Path, State},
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

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/eq/{channel}/{band}", get(get_eq_param))
        .route("/eq", post(set_eq_param))
        .route("/eq/bypass", get(get_bypass).post(set_bypass))
}

async fn get_eq_param(
    State(state): State<crate::AppState>,
    Path((channel, band)): Path<(u8, u8)>,
) -> Result<Json<FilterPacket>, StatusCode> {
    let client = state.dspi.lock().await;
    let packet = client
        .get_eq_param(channel, band)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(packet))
}

async fn set_eq_param(
    State(state): State<crate::AppState>,
    Json(packet): Json<FilterPacket>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_eq_param(&packet)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_bypass(
    State(state): State<crate::AppState>,
) -> Result<Json<BoolResponse>, StatusCode> {
    let client = state.dspi.lock().await;
    let value = client
        .get_bypass()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(BoolResponse { value }))
}

async fn set_bypass(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetBypassRequest>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_bypass(payload.enabled)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}
