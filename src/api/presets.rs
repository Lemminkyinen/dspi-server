use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
};
use serde::Serialize;

#[derive(Serialize)]
struct PresetInfo {
    slot: u8,
    name: String,
    active: bool,
}

#[derive(Serialize)]
struct PresetsResponse {
    presets: Vec<PresetInfo>,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/presets", get(get_presets))
        .route("/presets/load/{slot}", post(load_preset))
        .route("/presets/save/{slot}", post(save_preset))
        .route("/presets/name/{slot}", patch(set_preset_name))
}

async fn get_presets(State(state): State<crate::AppState>) -> Json<PresetsResponse> {
    let active = state
        .dspi
        .with_client(|c| c.get_active_preset())
        .await
        .unwrap_or(0);

    let mut presets = Vec::new();
    for slot in 0..10 {
        let name = state
            .dspi
            .with_client(|c| c.get_preset_name(slot))
            .await
            .unwrap_or_else(|_| "Unknown".to_string());

        presets.push(PresetInfo {
            slot,
            name,
            active: slot == active,
        });
    }

    Json(PresetsResponse { presets })
}

async fn load_preset(
    State(state): State<crate::AppState>,
    Path(slot): Path<u8>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    if slot >= 10 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Invalid slot index".into(),
            }),
        ));
    }

    state
        .dspi
        .with_client(|c| c.load_preset(slot))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
        })?;

    Ok(StatusCode::NO_CONTENT)
}

async fn save_preset(
    State(state): State<crate::AppState>,
    Path(slot): Path<u8>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    if slot >= 10 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Invalid slot index".into(),
            }),
        ));
    }

    state
        .dspi
        .with_client(|c| c.save_preset(slot))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
        })?;

    Ok(StatusCode::NO_CONTENT)
}

async fn set_preset_name(
    State(state): State<crate::AppState>,
    Path(slot): Path<u8>,
    Json(payload): Json<PresetNameRequest>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    if slot >= 10 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Invalid slot index".into(),
            }),
        ));
    }

    state
        .dspi
        .with_client(|c| c.set_preset_name(slot, &payload.name))
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
        })?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
struct PresetNameRequest {
    name: String,
}
