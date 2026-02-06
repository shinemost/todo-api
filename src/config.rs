use sqlx::PgPool;
use dotenv::dotenv;
use std::env;

/// 全局应用状态
/// 通过 Axum 的 State 提取器，所有 Handler 都能访问
#[derive(Clone)]
pub struct AppState {
    pub db:                   PgPool,
    pub jwt_secret:           String,
    pub jwt_expiration_hours: i64,
}

impl AppState {
    pub async fn new() -> Self {
        dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        let jwt_secret = env::var("JWT_SECRET")
            .expect("JWT_SECRET must be set");
        let jwt_expiration_hours: i64 = env::var("JWT_EXPIRATION_HOURS")
            .unwrap_or_else(|_| "24".to_string())
            .parse()
            .unwrap_or(24);

        let db = crate::db::create_pool(&database_url).await;
        crate::db::run_migrations(&db).await;

        AppState { db, jwt_secret, jwt_expiration_hours }
    }
}