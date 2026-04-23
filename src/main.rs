use tokio::net::TcpListener as TokioTcpListener;
use axum_to_production::startup::run;
use axum_to_production::configuration::get_configuration;
use sqlx::PgPool;
use tracing::Level;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        // all spans/events with a level higher than TRACE (e.g, info, warn, etc.)
        // will be written to stdout.
        .with_max_level(Level::TRACE)
        // sets this to be the default, global subscriber for this application.
        .init();

    // Panic if we can't read configuration
    let configuration = get_configuration().expect("Failed to read configuration.");
    let connection_pool = PgPool::connect(&configuration.database.connection_string())
        .await.expect("Failed to create Postgres connection pool.");
    // 1. Convert std::net::TcpListener to tokio::net::TcpListener
    // Axum depends on tokio's non-blocking listener
    let address = format!("127.0.0.1:{}", configuration.application_port);
    let tokio_listener = TokioTcpListener::bind(address).await?;
    
    // 2. Run the service
    // Note: Since run is now async, we need to .await
    run(tokio_listener, connection_pool).await
}
