mod eq;
mod matrix;
mod system;
mod volume;

use axum::Router;

pub fn router() -> Router<crate::AppState> {
    Router::new()
        .merge(volume::router())
        .merge(eq::router())
        .merge(system::router())
        .merge(matrix::router())
}
