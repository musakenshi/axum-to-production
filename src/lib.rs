use axum::{
    http::StatusCode,
    routing::get,
    Router,
};
use tokio::net::TcpListener as TokioTcpListener;
use tracing::info;

async fn health_check() -> StatusCode {
    StatusCode::OK
}

pub async fn run(listener: TokioTcpListener) -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/health_check", get(health_check));
    info!("Starting server on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await?;
    Ok(())
}
