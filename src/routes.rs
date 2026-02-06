use axum::{Router, routing::{get, post}};
use crate::{
    handlers::{ auth, todos},
    auth::auth_middleware,
};
use axum::middleware;

pub fn app_router(state: crate::config::AppState) -> Router {
    // 公开路由：不需要认证
    let public_routes = Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login));

    // 受保护路由：需要有效 JWT
    let protected_routes = Router::new()
        .route("/todos", get(todos::list_todos).post(todos::create_todo))
        .route("/todos/{id}", get(todos::get_todo)
                            .put(todos::update_todo)
                            .delete(todos::delete_todo))
        // 核心：对这组路由应用认证中间件
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 合并路由树
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(state)
}