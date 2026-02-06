mod config;
mod db;
mod errors;
mod auth;
mod models;
mod handlers;
mod routes;

use  tokio::net::TcpListener;
use  tower_http::cors::CorsLayer;
use  tower_http::trace::TraceLayer;

#[tokio::main]
async fn  main() {
       // 初始化日志
      tracing_subscriber::fmt()
            .with_env_filter(
                  tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_|  "todo_api=debug,tower_http=debug".into())
            )
            .init();

       // 初始化应用状态
       let  state = config::AppState::new().await;
      tracing::info!("Database connected and migrations applied");

       // 构建路由
       let  app = routes::app_router(state)
            .layer(TraceLayer::new_for_http())     // HTTP 请求追踪
            .layer(
                  CorsLayer::new()
                        .allow_origin(axum::http::header::HeaderValue::from_static("http://localhost:3000"))
                        .allow_methods([
                              axum::http::Method::GET,
                              axum::http::Method::POST,
                              axum::http::Method::PUT,
                              axum::http::Method::DELETE,
                        ])
                        .allow_headers([axum::http::header::CONTENT_TYPE, axum::http::header::AUTHORIZATION])
            );

       // 启动服务器
       let  listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
      tracing::info!("Server listening on http://0.0.0.0:8080");
      axum::serve(listener, app).await.unwrap();
}
