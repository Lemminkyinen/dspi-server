mod api;
mod device;

use axum::Router;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::services::ServeDir;

#[derive(Clone)]
pub struct AppState {
    pub dspi: Arc<Mutex<device::usb::DSPiClientConnected>>,
}

#[tokio::main]
async fn main() {
    let client = device::usb::DSPiClient::new()
        .connect()
        .expect("failed to connect to DSPi");

    let state = AppState {
        dspi: Arc::new(Mutex::new(client)),
    };

    let app = Router::new()
        .merge(api::router())
        .fallback_service(ServeDir::new("web"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
