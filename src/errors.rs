use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

/// 应用级别的错误枚举
/// 每个变体对应一种 HTTP 错误状态码
#[derive(Error, Debug)]
 pub enum AppError {
    /// 400 — 请求参数不合法
    #[error("Validation error: {0}")]
    Validation(String),

    /// 401 — 未认证或 Token 无效
    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    /// 403 — 有认证但无权限
    #[error("Forbidden: {0}")]
    Forbidden(String),

    /// 404 — 资源不存在
    #[error("Not found: {0}")]
    NotFound(String),

    /// 409 — 冲突（如重复注册）
    #[error("Conflict: {0}")]
    Conflict(String),

    /// 500 — 内部错误（用 anyhow 包装详细信息）
    #[error("Internal error")]
    Internal(anyhow::Error),
}

/// API 错误响应的 JSON 结构
#[derive(Serialize)]
struct ErrorResponse {
    error:      String,
    message:    String,
    status_code: u16,
}

/// 核心实现：将 AppError 转换为 HTTP 响应
/// 这是 Axum 错误处理机制的入口点
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match &self {
            AppError::Validation(msg) => (StatusCode::BAD_REQUEST,       "VALIDATION_ERROR", msg.clone()),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED,    "UNAUTHORIZED",     msg.clone()),
            AppError::Forbidden(msg)   => (StatusCode::FORBIDDEN,        "FORBIDDEN",        msg.clone()),
            AppError::NotFound(msg)    => (StatusCode::NOT_FOUND,        "NOT_FOUND",        msg.clone()),
            AppError::Conflict(msg)    => (StatusCode::CONFLICT,         "CONFLICT",         msg.clone()),
            AppError::Internal(err)    => {
                // 内部错误：记录详细信息，但不暴露给客户端
                tracing::error!("Internal error: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", "An internal error occurred".to_string())
            }
        };

        let body = ErrorResponse {
            error:       error_type.to_string(),
            message,
            status_code: status.as_u16(),
        };

        (status, Json(body)).into_response()
    }
}

/// 方便的类型别名，让 Handler 返回值更简洁
pub type Result<T> = std::result::Result<T, AppError>;