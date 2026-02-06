use   serde::{Deserialize, Serialize};
use   uuid::Uuid;
use   chrono::{DateTime, Utc};

// ── 用户 ──────────────────────────────────────
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct   User   {
          pub   id:                        Uuid,
          pub   email:                   String,
          pub   username:            String,
          pub   password_hash:   String,
          pub   created_at:        DateTime<Utc>,
}

/// API 响应用的用户对象 — 注意：不包含 password_hash！
#[derive(Debug, Serialize)]
pub struct   UserResponse   {
          pub   id:                 Uuid,
          pub   email:            String,
          pub   username:       String,
          pub   created_at: DateTime<Utc>,
}

impl From<User>   for   UserResponse {
          fn   from(user: User) ->   Self   {
                UserResponse {
                        id:                 user.id,
                        email:            user.email,
                        username:     user.username,
                        created_at: user.created_at,
                }
        }
}

// ── 笔记 ─────────────────────────────────────
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct   Todo   {
          pub   id:                 Uuid,
          pub   user_id:        Uuid,
          pub   title:            String,
          pub   completed:    bool,
          pub   created_at: DateTime<Utc>,
          pub   updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct   CreateTodoRequest   {
          pub   title:   String,
}

#[derive(Debug, Deserialize)]
pub struct   UpdateTodoRequest   {
          pub   title:           Option<String>,
          pub   completed:   Option<bool>,
}