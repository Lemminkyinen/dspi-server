mod eq;
mod matrix;
mod system;
mod volume;

use axum::{Router, http::StatusCode};

/// Map a USB error to an HTTP status: 503 when the device is not
/// connected, 500 for any other device error.
fn usb_error_status(err: rusb::Error) -> StatusCode {
    match err {
        rusb::Error::NoDevice => StatusCode::SERVICE_UNAVAILABLE,
        _ => {
            eprintln!("Internal server error from USB request: {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .merge(volume::router())
        .merge(eq::router())
        .merge(system::router())
        .merge(matrix::router())
}
