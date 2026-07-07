use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct FloatResponse {
    value: f32,
}

#[derive(Deserialize)]
struct SetVolumeRequest {
    value: f32,
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route(
            "/volume/master",
            get(get_master_volume).post(set_master_volume),
        )
        .route("/preamp", get(get_preamp).post(set_preamp))
        .route("/preamp/{channel}", get(get_preamp_ch).post(set_preamp_ch))
}

async fn get_master_volume(
    State(state): State<crate::AppState>,
) -> Result<Json<FloatResponse>, StatusCode> {
    let client = state.dspi.lock().await;
    let value = client
        .get_master_volume()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(FloatResponse { value }))
}

async fn set_master_volume(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetVolumeRequest>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_master_volume(payload.value)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_preamp(
    State(state): State<crate::AppState>,
) -> Result<Json<FloatResponse>, StatusCode> {
    let client = state.dspi.lock().await;
    let value = client
        .get_preamp()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(FloatResponse { value }))
}

async fn set_preamp(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetVolumeRequest>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_preamp(payload.value)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_preamp_ch(
    State(state): State<crate::AppState>,
    Path(channel): Path<u8>,
) -> Result<Json<FloatResponse>, StatusCode> {
    let client = state.dspi.lock().await;
    let value = client
        .get_preamp_ch(channel)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(FloatResponse { value }))
}

async fn set_preamp_ch(
    State(state): State<crate::AppState>,
    Path(channel): Path<u8>,
    Json(payload): Json<SetVolumeRequest>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_preamp_ch(channel, payload.value)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}
