use  axum::{
      extract::{Path, State, Json},
      http::StatusCode,
};
use  uuid::Uuid;
use  crate::models::{Todo, CreateTodoRequest, UpdateTodoRequest};
use  crate::errors::AppError;
use  crate::config::AppState;
use  crate::auth::CurrentUser;   // 从 JWT 中间件提取出来的用户信息

// ──────────────────────────────────────────────
// 看看 Extractor 是多么优雅：
// - State<AppState>    →   自动提取全局状态（含 DB Pool）
// - CurrentUser          →   自动从 JWT 中间件获取当前用户
// - Path<Uuid>            →   自动从 URL 路径解析 UUID
// - Json<...>             →   自动反序列化请求体
// 所有这些都是通过类型推断完成的！
// ──────────────────────────────────────────────

/// GET /todos — 获取当前用户的所有笔记
pub(crate) async fn  list_todos(
      State(state): State<AppState>,
      CurrentUser(user_id): CurrentUser,
) ->  Result<Json<Vec<Todo>>, AppError> {
       let  todos = crate::db::get_todos_by_user(&state.db, user_id).await?;
       Ok(Json(todos))
}

/// POST /todos — 创建新笔记
pub(crate) async fn  create_todo(
      State(state): State<AppState>,
      CurrentUser(user_id): CurrentUser,
      Json(payload): Json<CreateTodoRequest>,
) ->  Result<(StatusCode, Json<Todo>), AppError> {
       let  todo = crate::db::create_todo(&state.db, user_id, payload).await?;
       Ok((StatusCode::CREATED, Json(todo)))
}

/// GET /todos/:id — 获取单条笔记
pub(crate) async fn  get_todo(
      State(state): State<AppState>,
      CurrentUser(user_id): CurrentUser,
      Path(todo_id): Path<Uuid>,
) ->  Result<Json<Todo>, AppError> {
       let  todo = crate::db::get_todo(&state.db, user_id, todo_id)
            .await?
            .ok_or(AppError::NotFound("Todo not found".to_string()))?;
       Ok(Json(todo))
}

/// PUT /todos/:id — 更新笔记
pub(crate) async fn  update_todo(
      State(state): State<AppState>,
      CurrentUser(user_id): CurrentUser,
      Path(todo_id): Path<Uuid>,
      Json(payload): Json<UpdateTodoRequest>,
) ->  Result<Json<Todo>, AppError> {
       let  todo = crate::db::update_todo(&state.db, user_id, todo_id, payload)
            .await?
            .ok_or(AppError::NotFound("Todo not found".to_string()))?;
       Ok(Json(todo))
}

/// DELETE /todos/:id — 删除笔记
pub(crate) async fn  delete_todo(
      State(state): State<AppState>,
      CurrentUser(user_id): CurrentUser,
      Path(todo_id): Path<Uuid>,
) ->  Result<StatusCode, AppError> {
       let  deleted = crate::db::delete_todo(&state.db, user_id, todo_id).await?;
       if  deleted {
             Ok(StatusCode::NO_CONTENT)
      }  else  {
             Err(AppError::NotFound("Todo not found".to_string()))
      }
}