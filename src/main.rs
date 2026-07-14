mod api;
mod device;

use axum::Router;
use std::sync::Arc;
use std::time::Duration;
use tower_http::services::ServeDir;

#[derive(Clone)]
pub struct AppState {
    pub dspi: Arc<device::usb::DSPiManager>,
}

#[tokio::main]
async fn main() {
    let dspi = Arc::new(device::usb::DSPiManager::new());

    if !dspi.check_connection().await {
        println!("DSPi not connected, waiting for it to be plugged in");
    }

    // Probe the device periodically so it reconnects after being plugged
    // back in even when no HTTP requests are coming in.
    let probe = dspi.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(2));
        loop {
            interval.tick().await;
            probe.check_connection().await;
        }
    });

    let state = AppState { dspi };

    let app = Router::new()
        .merge(api::router())
        .fallback_service(ServeDir::new("web"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
