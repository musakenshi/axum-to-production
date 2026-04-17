use tokio::net::TcpListener as TokioTcpListener;
use axum_to_production::startup::run;
use axum_to_production::configuration::get_configuration;
use sqlx::PgPool;

#[tokio::main]
async fn main() {

    let configuration = get_configuration().expect("Failed to read configuration.");
    let connection_pool = PgPool::connect(&configuration.database.connection_string())
        .await.expect("Failed to create Postgres connection pool.");
    // 1. 将 std::net::TcpListener 转换为 tokio::net::TcpListener
    // Axum 依赖 tokio 的非阻塞监听器
    let address = format!("127.0.0.1:{}", configuration.application_port);
    let tokio_listener = TokioTcpListener::bind(address)
        .await.unwrap();
    // 2. 运行服务
    // 注意：由于 run 现在是 async 的，我们需要 .await
    run(tokio_listener, connection_pool).await.unwrap();

}
