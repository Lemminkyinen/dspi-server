use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};

use crate::device::models::MatrixRoutePacket;

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/matrix/{input}/{output}", get(get_matrix_route))
        .route("/matrix", post(set_matrix_route))
}

#[axum::debug_handler]
pub async fn get_matrix_route(
    State(state): State<crate::AppState>,
    Path((input, output)): Path<(u8, u8)>,
) -> Result<Json<crate::device::models::MatrixRoutePacket>, StatusCode> {
    let client = state.dspi.lock().await;
    let packet = client
        .get_matrix_route(input, output)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(packet))
}
async fn set_matrix_route(
    State(state): State<crate::AppState>,
    Json(packet): Json<MatrixRoutePacket>,
) -> Result<StatusCode, StatusCode> {
    let client = state.dspi.lock().await;
    client
        .set_matrix_route(&packet)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}
