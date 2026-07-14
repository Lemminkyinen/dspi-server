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
    let packet = state
        .dspi
        .with_client(|c| c.get_matrix_route(input, output))
        .await
        .map_err(super::usb_error_status)?;

    Ok(Json(packet))
}
async fn set_matrix_route(
    State(state): State<crate::AppState>,
    Json(packet): Json<MatrixRoutePacket>,
) -> Result<StatusCode, StatusCode> {
    state
        .dspi
        .with_client(|c| c.set_matrix_route(&packet))
        .await
        .map_err(super::usb_error_status)?;
    Ok(StatusCode::NO_CONTENT)
}
