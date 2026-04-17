
use crate::routes::{health_check, subscribe};

use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use tokio::net::TcpListener as TokioTcpListener;
use tracing::info;

pub async fn run(listener: TokioTcpListener, pool: PgPool) -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/health_check", get(health_check))
        .route("/subscriptions", post(subscribe))
        .with_state(pool);
    info!("Starting server on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await?;
    Ok(())
}
