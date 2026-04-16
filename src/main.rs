use axum_to_production::run;
use tokio::net::TcpListener as TokioTcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // 1. 初始化 tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env()
            .add_directive(tracing::Level::INFO.into()))
        .init();

    // 2. 绑定监听器
    let tokio_listener = TokioTcpListener::bind("127.0.0.1:3000")
        .await.unwrap();

    // 3. 运行服务
    run(tokio_listener).await.unwrap();
}
