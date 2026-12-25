//! 样例：路由分层 —— 同路径多方法 + nest 嵌套路由（第 26.5 节）
//! 运行：cargo run -p ch26 --bin nested_routes
//! 说明：.route("/users", get(...).post(...)) 同路径多方法；nest("/users", router) 组织功能域。

use axum::{
    http::{Request, StatusCode},
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn list_users() -> Json<Value> {
    Json(json!(["alice", "bob"]))
}
async fn create_user(Json(name): Json<String>) -> Json<Value> {
    Json(json!({ "created": name }))
}
async fn get_user() -> Json<Value> {
    Json(json!({ "id": 1 }))
}
async fn update_user() -> Json<Value> {
    Json(json!({ "updated": true }))
}
async fn delete_user() -> StatusCode {
    StatusCode::NO_CONTENT
}
async fn health() -> &'static str {
    "up"
}

fn users_router() -> Router {
    Router::new()
        .route("/", get(list_users))
        .route(
            "/{id}",
            get(get_user).put(update_user).delete(delete_user),
        )
}

fn main_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .nest("/users", users_router()) // /users, /users/123
        .route("/users", axum::routing::post(create_user))
}

#[tokio::main]
async fn main() {
    let app = main_router();

    async fn ask(app: &Router, method: &str, uri: &str, body: Option<&str>) -> (StatusCode, String) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.unwrap_or("").to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    let s = ask(&app, "GET", "/health", None).await;
    assert_eq!(s.0, StatusCode::OK);
    assert_eq!(s.1, "up");

    let s = ask(&app, "GET", "/users", None).await;
    assert_eq!(s.0, StatusCode::OK);
    assert_eq!(s.1, r#"["alice","bob"]"#);

    let s = ask(&app, "POST", "/users", Some("\"carol\"")).await;
    assert_eq!(s.0, StatusCode::OK);
    assert!(s.1.contains("carol"));

    let s = ask(&app, "GET", "/users/123", None).await;
    assert_eq!(s.0, StatusCode::OK);
    assert!(s.1.contains("id"));

    let s = ask(&app, "DELETE", "/users/123", None).await;
    assert_eq!(s.0, StatusCode::NO_CONTENT);

    let s = ask(&app, "PUT", "/users/123", None).await;
    assert_eq!(s.0, StatusCode::OK);
    assert!(s.1.contains("true"));

    println!("nested_routes 样例运行通过（多方法 + nest 全部命中）");
}