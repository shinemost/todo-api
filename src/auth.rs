use crate::config::AppState;
use crate::errors::AppError;
use axum::extract::State;
use axum::http::request::Parts;
use axum::Json;
use axum::{
    extract::{FromRequestParts, Request},
    http::{header, StatusCode},
    middleware::Next,
    response::IntoResponse,
    response::Response,
};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── JWT Claims 定义 ────────────────────────────
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JwtClaims {
    pub sub: String, // 用户 ID
    pub exp: i64,    // 过期时间
    pub iat: i64,    // 签发时间
}

// ── Token 签发 ─────────────────────────────────

/// 给定用户 ID，生成一个新的 JWT
pub fn generate_token(
    user_id: Uuid,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = JwtClaims {
        sub: user_id.to_string(),
        exp: (now + chrono::Duration::hours(expiration_hours)).timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(), // 默认使用 HS256 算法
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to generate token: {}", e)))
}

// ── Token 验证 ─────────────────────────────────

/// 解析并验证 JWT，返回 Claims
pub fn verify_token(token: &str, secret: &str) -> Result<JwtClaims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true; // 明确启用过期验证

    decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
            AppError::Unauthorized("Token has expired".to_string())
        }
        jsonwebtoken::errors::ErrorKind::InvalidSignature => {
            AppError::Unauthorized("Invalid token signature".to_string())
        }
        _ => AppError::Unauthorized(format!("Invalid token: {}", e)),
    })
}

// ── 中间件函数 ─────────────────────────────────

/// Axum 中间件：从 Authorization Header 提取并验证 JWT
/// 验证通过后，将用户 ID 写入请求的 Extensions，供后续 Handler 使用
pub async fn auth_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    // 1. 从 Authorization Header 提取 Bearer Token
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.to_string());

    let token = match token {
        Some(t) => t,
        None => {
            // 直接返回元组，axum::Json 会自动实现 IntoResponse
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "error": "Missing or invalid Authorization header"
                })),
            )
                .into_response();
        }
    };

    // 2. 验证 Token
    let claims = match verify_token(&token, &state.jwt_secret) {
        Ok(claims) => claims,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({  "error": e.to_string() })),
            )
                .into_response();
        }
    };

    // 3. 将用户 ID 写入请求扩展
    let user_id: Uuid = claims.sub.parse().unwrap_or_default();
    let mut request = request;
    request.extensions_mut().insert(user_id);

    // 4. 继续处理下一个中间件或 Handler
    next.run(request).await
}

// ── 自定义 Extractor：CurrentUser ──────────────
// 这是让 Handler 签名变得优雅的关键

pub struct CurrentUser(pub Uuid);

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = (StatusCode, axum::Json<serde_json::Value>);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Uuid>()
            .copied()
            .map(CurrentUser)
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    axum::Json(serde_json::json!({  "error":  "Not authenticated"  })),
                )
            })
    }
}
