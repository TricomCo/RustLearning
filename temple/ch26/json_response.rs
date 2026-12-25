//! 样例：返回 JSON 与状态码（第 26.4 节）
//! 运行：cargo run -p ch26 --bin json_response
//! 说明：(StatusCode, Json) 元组即 IntoResponse，可自由组合状态码与响应体。

use axum::{
    http::{Request, StatusCode},
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde::Serialize;
use serde_json::Value;
use tower::ServiceExt;

#[derive(Serialize)]
struct ApiResponse<T> {
    code: u32,
    data: T,
    message: String,
}

impl<T: Serialize> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self {
            code: 0,
            data,
            message: "ok".into(),
        }
    }
}

async fn api_ok() -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::ok("欢迎")))
}

async fn not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(Value::from("资源不存在")),
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ok", get(api_ok))
        .route("/missing", get(not_found));

    async fn ask(app: &Router, uri: &str) -> (StatusCode, Value) {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    let (s, body) = ask(&app, "/ok").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body["code"], 0);
    assert_eq!(body["data"], "欢迎");

    let (s, body) = ask(&app, "/missing").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(body, Value::from("资源不存在"));

    println!("json_response 样例运行通过（200/404 与 JSON 序列化正确）");
}