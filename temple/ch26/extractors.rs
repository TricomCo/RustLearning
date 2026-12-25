//! 样例：请求提取器 —— Path / Query / Json（第 26.3 节）
//! 运行：cargo run -p ch26 --bin extractors
//! 说明：handler 形参只要是实现 FromRequest 的类型就自动填充。

use axum::{
    extract::{Path, Query},
    http::Request,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;
use tower::ServiceExt;

// 单个路径参数
async fn user_by_id(Path(id): Path<u32>) -> String {
    format!("查询用户 #{id}")
}

// 多路径参数用结构体
#[derive(Deserialize)]
struct PathParams {
    user_id: u32,
    post_id: u32,
}
async fn show_post(Path(p): Path<PathParams>) -> String {
    format!("post/{}/{}", p.user_id, p.post_id)
}

// 查询字符串
#[derive(Deserialize)]
struct SearchParams {
    q: String,
    page: Option<u32>,
}
async fn search(Query(p): Query<SearchParams>) -> String {
    let page = p.page.unwrap_or(1);
    format!("搜索 {}, 第 {page} 页", p.q)
}

// JSON Body + JSON 响应
#[derive(Deserialize)]
struct CreateUser {
    name: String,
    email: String,
}
async fn create_user(Json(body): Json<CreateUser>) -> Json<Value> {
    Json(serde_json::json!({
        "id": 1,
        "name": body.name,
        "email": body.email,
        "status": "created"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users/{id}", get(user_by_id))
        .route("/posts/{user_id}/{post_id}", get(show_post))
        .route("/search", get(search))
        .route("/users", axum::routing::post(create_user));

    async fn ask(app: &Router, req: Request<axum::body::Body>) -> (axum::http::StatusCode, String) {
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    let (s, body) = ask(
        &app,
        Request::builder().uri("/users/42").body(axum::body::Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(s, axum::http::StatusCode::OK);
    assert_eq!(body, "查询用户 #42");

    let (_, body) = ask(
        &app,
        Request::builder().uri("/posts/3/7").body(axum::body::Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(body, "post/3/7");

    let (_, body) = ask(
        &app,
        Request::builder().uri("/search?q=rust&page=2").body(axum::body::Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(body, "搜索 rust, 第 2 页");

    let (_, body) = ask(
        &app,
        Request::builder()
            .method("POST")
            .uri("/users")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(r#"{"name":"alice","email":"a@b.c"}"#))
            .unwrap(),
    )
    .await;
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["name"], "alice");
    assert_eq!(v["status"], "created");

    println!("extractors 样例运行通过（Path/Query/Json 全部提取正确）");
}