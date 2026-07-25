mod api;
mod device;

use axum::Router;
use std::sync::Arc;
use std::time::Duration;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub dspi: Arc<device::usb::DSPiManager>,
    pub eq_cache: Arc<api::cache::EqCache>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    tracing::info!("Starting DSPi server...");

    let dspi = Arc::new(device::usb::DSPiManager::new());

    if !dspi.check_connection().await {
        tracing::info!("DSPi not connected, waiting for it to be plugged in");
    }

    // Probe the device periodically so it reconnects after being plugged
    // back in even when no HTTP requests are coming in.
    let eq_cache = Arc::new(api::cache::EqCache::new());
    let state = AppState {
        dspi: dspi.clone(),
        eq_cache: eq_cache.clone(),
    };

    let probe_dspi = dspi.clone();
    let probe_cache = eq_cache.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(2));
        let mut was_connected = probe_dspi.check_connection().await;

        if was_connected {
            let _ = probe_cache.populate(probe_dspi.clone()).await;
        }

        loop {
            interval.tick().await;
            let is_connected = probe_dspi.check_connection().await;
            if is_connected && !was_connected {
                tracing::info!("DSPi connected, populating cache...");
                let _ = probe_cache.populate(probe_dspi.clone()).await;
            }
            was_connected = is_connected;
        }
    });

    let app = Router::new()
        .merge(api::router())
        .fallback_service(ServeDir::new("web"))
        .layer(
            TraceLayer::new_for_http()
                .on_request(
                    |request: &axum::http::Request<axum::body::Body>, _span: &tracing::Span| {
                        tracing::info!("Incoming request: {} {}", request.method(), request.uri());
                    },
                )
                .on_response(
                    |response: &axum::http::Response<axum::body::Body>,
                     latency: std::time::Duration,
                     _span: &tracing::Span| {
                        tracing::info!("Response status: {} took {:?}", response.status(), latency);
                    },
                ),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
