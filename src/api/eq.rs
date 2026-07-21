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

#[derive(Serialize)]
struct SupportedBandsResponse {
    bands: Vec<u8>,
}

#[derive(Debug, Deserialize)]
struct SetBypassRequest {
    enabled: bool,
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .route("/eq/supported/{channel}", get(get_supported_bands))
        .route("/eq/{channel}/{band}", get(get_eq_param))
        .route("/eq", post(set_eq_param))
        .route("/eq/bypass", get(get_bypass).post(set_bypass))
}

fn default_eq_packet(channel: u8, band: u8) -> FilterPacket {
    FilterPacket {
        channel,
        band,
        filter_type: crate::device::models::FilterType::Flat,
        reserved: 0,
        freq: 1000.0,
        q: 0.707,
        gain_db: 0.0,
    }
}

async fn get_supported_bands(
    State(state): State<crate::AppState>,
    Path(channel): Path<u8>,
) -> Result<Json<SupportedBandsResponse>, StatusCode> {
    eprintln!("REQ GET /eq/supported/{channel} payload=(none)");

    let mut bands = Vec::new();
    for band in 0u8..10u8 {
        match state
            .dspi
            .with_client(|c| c.get_eq_param(channel, band))
            .await
        {
            Ok(_) => bands.push(band),
            Err(rusb::Error::Pipe) => {
                eprintln!("GET /eq/supported/{channel}: band {band} unsupported (Pipe)");
            }
            Err(err) => {
                eprintln!("GET /eq/supported/{channel} failed at band {band}: {err}");
                return Err(super::usb_error_status(err));
            }
        }
    }

    eprintln!("RESP GET /eq/supported/{channel} payload={{bands:{bands:?}}}");
    Ok(Json(SupportedBandsResponse { bands }))
}

async fn get_eq_param(
    State(state): State<crate::AppState>,
    Path((channel, band)): Path<(u8, u8)>,
) -> Result<Json<FilterPacket>, StatusCode> {
    eprintln!("REQ GET /eq/{channel}/{band} payload=(none)");

    match state
        .dspi
        .with_client(|c| c.get_eq_param(channel, band))
        .await
    {
        Ok(packet) => {
            eprintln!("RESP GET /eq/{channel}/{band} payload={:?}", packet);
            Ok(Json(packet))
        }
        Err(rusb::Error::Pipe) => {
            eprintln!("GET /eq/{channel}/{band} stalled (Pipe); returning Flat default packet");
            Ok(Json(default_eq_packet(channel, band)))
        }
        Err(err) => {
            eprintln!("GET /eq/{channel}/{band} failed: {err}");
            Err(super::usb_error_status(err))
        }
    }
}

async fn set_eq_param(
    State(state): State<crate::AppState>,
    Json(packet): Json<FilterPacket>,
) -> Result<StatusCode, StatusCode> {
    eprintln!("REQ POST /eq payload={:?}", packet);

    match state
        .dspi
        .with_client(|c| c.get_eq_param(packet.channel, packet.band))
        .await
    {
        Ok(_) => {}
        Err(rusb::Error::Pipe) => {
            eprintln!(
                "POST /eq unsupported target: channel={} band={} (Pipe on probe)",
                packet.channel, packet.band
            );
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        Err(err) => {
            eprintln!(
                "POST /eq probe failed for channel={} band={}: {}",
                packet.channel, packet.band, err
            );
            return Err(super::usb_error_status(err));
        }
    }

    state
        .dspi
        .with_client(|c| c.set_eq_param(&packet))
        .await
        .map_err(|err| {
            eprintln!(
                "POST /eq failed for channel={} band={}: {}",
                packet.channel, packet.band, err
            );
            super::usb_error_status(err)
        })?;

    eprintln!(
        "RESP POST /eq payload={{channel:{}, band:{}}}",
        packet.channel, packet.band
    );

    Ok(StatusCode::NO_CONTENT)
}

async fn get_bypass(
    State(state): State<crate::AppState>,
) -> Result<Json<BoolResponse>, StatusCode> {
    eprintln!("REQ GET /eq/bypass payload=(none)");

    let value = state
        .dspi
        .with_client(|c| c.get_bypass())
        .await
        .map_err(super::usb_error_status)?;

    eprintln!("RESP GET /eq/bypass payload={{value:{}}}", value);

    Ok(Json(BoolResponse { value }))
}

async fn set_bypass(
    State(state): State<crate::AppState>,
    Json(payload): Json<SetBypassRequest>,
) -> Result<StatusCode, StatusCode> {
    eprintln!("REQ POST /eq/bypass payload={:?}", payload);

    state
        .dspi
        .with_client(|c| c.set_bypass(payload.enabled))
        .await
        .map_err(super::usb_error_status)?;

    eprintln!(
        "RESP POST /eq/bypass payload={{enabled:{}}}",
        payload.enabled
    );

    Ok(StatusCode::NO_CONTENT)
}
