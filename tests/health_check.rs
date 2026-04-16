// tests/health_check_test.rs (建议文件名)
use std::net::TcpListener;
use tokio::net::TcpListener as TokioTcpListener;
// 必须引入 Tokio 的监听器
use axum_to_production::run;
// 确保你的 crate 名称正确
use tracing_subscriber;

// 辅助函数：用于启动测试应用
// 注意：由于 run 函数现在是 async，spawn_app 也必须是 async
async fn spawn_app() -> String {
    // 1. 使用 std::net::TcpListener 绑定随机端口
    let std_listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = std_listener.local_addr().unwrap().port();

    // 2. 将 std::net::TcpListener 转换为 tokio::net::TcpListener
    // 这是 Axum 运行所必须的
    std_listener.set_nonblocking(true).expect("Failed to set non-blocking");
    let tokio_listener = TokioTcpListener::from_std(std_listener)
        .expect("Failed to convert to Tokio listener");

    // 3. 启动服务器

    // 注意：由于 run 现在是 async，我们需要 tokio::spawn 一个异步任务
    tokio::spawn(async move {
        run(tokio_listener).await.expect("Application error");
    });

    // 4. 返回可访问的地址
    format!("http://127.0.0.1:{}", port)
}

#[tokio::test]
async fn health_check_works() {
    // --- Arrange (准备阶段) ---
    // 初始化日志记录器，这样我们在测试时可以看到 trace 里的信息
    let _tracing = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .try_init()
        .ok(); // 忽略多次初始化错误

    let address = spawn_app().await; // 注意这里要 .await
    let client = reqwest::Client::new();

    // --- Act (执行阶段) ---
    let response = client
        .get(&format!("{}/health_check", &address))
        .send()
        .await
        .expect("Failed to execute request.");

    // --- Assert (断言阶段) ---
    assert!(response.status().is_success());
    // 在 Axum 中，空的响应体长度通常为 0
    assert_eq!(Some(0), response.content_length());
}
