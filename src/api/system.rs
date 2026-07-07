use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SystemStatusResponse {
    sample_rate: u32,
    temperature_c: f32,
}

pub fn router() -> Router<crate::AppState> {
    Router::new().route("/system/status", get(get_status))
}

async fn get_status(
    State(state): State<crate::AppState>,
) -> Result<Json<SystemStatusResponse>, StatusCode> {
    let client = state.dspi.lock().await;

    let sample_rate = client
        .get_sample_rate()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let temperature_c = client
        .get_system_temp()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SystemStatusResponse {
        sample_rate,
        temperature_c,
    }))
}
