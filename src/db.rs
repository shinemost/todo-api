use crate::errors::AppError;
use crate::models::*;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

/// 初始化数据库连接池
pub async fn create_pool(database_url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(10) // 最大连接数
        .min_connections(2) // 最小连接数（预热）
        .connect(database_url)
        .await
        .expect("Failed to create database pool")
}

/// 运行待处理的迁移
pub async fn run_migrations(pool: &PgPool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .expect("Failed to run migrations");
}

// ── 用户操作 ───────────────────────────────────

pub async fn create_user(
    pool: &PgPool,
    email: &str,
    username: &str,
    password_hash: &str,
) -> Result<User, AppError> {
    // query_as! 会在编译时验证 SQL 和返回类型的匹配
    sqlx::query_as!(
        User,
        "INSERT INTO users (email, username, password_hash)
                   VALUES ($1, $2, $3)
            RETURNING *",
        email,
        username,
        password_hash,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        // 检测唯一约束违反（重复 email）
        if e.to_string().contains("unique") {
            AppError::Conflict("Email already registered".to_string())
        } else {
            AppError::Internal(anyhow::anyhow!("Database error: {}", e))
        }
    })
}

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, AppError> {
    sqlx::query_as!(User, "SELECT * FROM users WHERE email = $1", email)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))
}

// ── 笔记操作 ───────────────────────────────────

pub async fn create_todo(
    pool: &PgPool,
    user_id: Uuid,
    payload: CreateTodoRequest,
) -> Result<Todo, AppError> {
    sqlx::query_as!(
        Todo,
        "INSERT INTO todos (user_id, title)
                   VALUES ($1, $2)
                   RETURNING *",
        user_id,
        payload.title,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))
}

pub async fn get_todos_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Todo>, AppError> {
    sqlx::query_as!(
        Todo,
        "SELECT * FROM todos WHERE user_id = $1 ORDER BY created_at DESC",
        user_id,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))
}

pub async fn get_todo(
    pool: &PgPool,
    user_id: Uuid,
    todo_id: Uuid,
) -> Result<Option<Todo>, AppError> {
    sqlx::query_as!(
        Todo,
        "SELECT * FROM todos WHERE id = $1 AND user_id = $2",
        todo_id,
        user_id, // 确保用户只能访问自己的笔记
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))
}

pub async fn update_todo(
    pool: &PgPool,
    user_id: Uuid,
    todo_id: Uuid,
    payload: UpdateTodoRequest,
) -> Result<Option<Todo>, AppError> {
    // 使用 COALESCE：如果新值为 NULL（即 None），则保留旧值
    sqlx::query_as!(
        Todo,
        "UPDATE todos
                   SET title         = COALESCE($1, title),
                           completed = COALESCE($2, completed),
                           updated_at = NOW()
                   WHERE id = $3 AND user_id = $4
                   RETURNING *",
        payload.title,
        payload.completed,
        todo_id,
        user_id,
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))
}

pub async fn delete_todo(pool: &PgPool, user_id: Uuid, todo_id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query!(
        "DELETE FROM todos WHERE id = $1 AND user_id = $2",
        todo_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    Ok(result.rows_affected() > 0)
}
