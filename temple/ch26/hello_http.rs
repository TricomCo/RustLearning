//! 样例：第一个 Axum 服务 —— Hello, HTTP!（第 26.2 节）
//! 运行：cargo run -p ch26 --bin hello_http
//! 说明：route("/", get(hello)) + axum::serve；本样例用 oneshot 发内存请求验证（等价 curl）。

use axum::{routing::get, Router};
use tower::ServiceExt;

async fn hello() -> &'static str {
    "Hello, HTTP!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));

    // oneshot：不占端口、直接内存里发一个 GET / 请求（等价 curl http://127.0.0.1:3000/）
    let response = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert_eq!(text, "Hello, HTTP!");
    println!("hello_http 样例运行通过：GET / → {text}");
}