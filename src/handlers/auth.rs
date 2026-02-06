use axum::{extract::{State, Json}, http::StatusCode};
use serde::{Deserialize, Serialize};
use crate::config::AppState;
use crate::errors::AppError;
use crate::auth::generate_token;
use crate::models::UserResponse;

#[derive(Deserialize)]
 pub struct RegisterRequest {
    pub email:    String,
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
 pub struct LoginRequest {
    pub email:    String,
    pub password: String,
}

#[derive(Serialize)]
 pub struct AuthResponse {
    pub token: String,
    pub user:  UserResponse,
}

/// POST /auth/register — 用户注册
 pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    // 1. 验证输入（简单示例，生产中用 validator crate）
    if payload.password.len() < 8 {
        return Err(AppError::Validation("Password must be at least 8 characters".to_string()));
    }
    if !payload.email.contains('@') {
        return Err(AppError::Validation("Invalid email format".to_string()));
    }

    // 2. 密码哈希
    let password_hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Hash error: {}", e)))?;

    // 3. 创建用户
    let user = crate::db::create_user(
        &state.db,
        &payload.email,
        &payload.username,
        &password_hash,
    ).await?;

    // 4. 生成 Token
    let token = generate_token(user.id, &state.jwt_secret, state.jwt_expiration_hours)?;

    Ok((StatusCode::CREATED, Json(AuthResponse {
        token,
        user: user.into(),
    })))
}

/// POST /auth/login — 用户登录
 pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    // 1. 查找用户
    let user = crate::db::find_user_by_email(&state.db, &payload.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

    // 2. 验证密码
    let password_valid = bcrypt::verify(&payload.password, &user.password_hash)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Verify error: {}", e)))?;

    if !password_valid {
        // ⚠️ 不要区分"用户不存在"和"密码错误"的错误信息
        // 这样做会泄露用户枚举信息
        return Err(AppError::Unauthorized("Invalid email or password".to_string()));
    }

    // 3. 生成 Token
    let token = generate_token(user.id, &state.jwt_secret, state.jwt_expiration_hours)?;

    Ok(Json(AuthResponse {
        token,
        user: user.into(),
    }))
}