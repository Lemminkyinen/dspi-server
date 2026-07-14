use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SystemStatusResponse {
    connected: bool,
    sample_rate: Option<u32>,
    temperature_c: Option<f32>,
}

pub fn router() -> Router<crate::AppState> {
    Router::new().route("/system/status", get(get_status))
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
