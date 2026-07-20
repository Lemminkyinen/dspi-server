use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SystemStatusResponse {
    connected: bool,
    sample_rate: Option<u32>,
    temperature_c: Option<f32>,
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/system/status", get(get_status))
        .route("/system/bootloader", axum::routing::post(enter_bootloader))
}

async fn get_status(State(state): State<crate::AppState>) -> Json<SystemStatusResponse> {
    let sample_rate = state.dspi.with_client(|c| c.get_sample_rate()).await.ok();
    let temperature_c = state.dspi.with_client(|c| c.get_system_temp()).await.ok();

    Json(SystemStatusResponse {
        connected: sample_rate.is_some(),
        sample_rate,
        temperature_c,
    })
}

/// Reboots the device into its UF2 bootloader for a firmware update.
///
/// Returns 503 only if no device was connected to begin with; the device
/// dropping off the bus as it reboots is treated as a successful request.
async fn enter_bootloader(State(state): State<crate::AppState>) -> Result<StatusCode, StatusCode> {
    state
        .dspi
        .enter_bootloader()
        .await
        .map_err(super::usb_error_status)?;
    Ok(StatusCode::NO_CONTENT)
}
