//! 样例：真·中间件 —— 统一日志 before/after（第 28.6 节）
//! 运行：cargo run -p ch28 --bin auth_middleware
//! 说明：middleware::from_fn 包裹全局路由，在每个请求前后打印日志；
//!       next.run(req) 是放行点。

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use std::{sync::atomic::{AtomicUsize, Ordering}, time::Instant};
use tower::ServiceExt;

// 用原子计数器统计中间件经历过的请求数（替代打印，便于自动化断言）
static LOGGED: AtomicUsize = AtomicUsize::new(0);

async fn logger(req: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    let start = Instant::now();

    // before（放行前的处理）
    LOGGED.fetch_add(1, Ordering::SeqCst);

    let res = next.run(req).await; // 放行

    // after（放行后的处理）
    let elapsed = start.elapsed().as_micros();
    // println!("<< {method} {path} {elapsed}us")  // 真实项目打印；这里走断言
    let _ = (&method, &path, elapsed);

    Ok(res.into_response())
}

async fn index() -> &'static str {
    "hello middleware"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(index)).layer(middleware::from_fn(logger));

    let req = Request::builder()
        .uri("/")
        .body(Body::from(""))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 中间件至少运行了一次（before 分支命中）
    assert!(
        LOGGED.load(Ordering::SeqCst) >= 1,
        "从中间件放行的请求必须被记录"
    );

    println!(
        "auth_middleware 样例运行通过（from_fn 中间件放行 + 记录次数={}）",
        LOGGED.load(Ordering::SeqCst)
    );
}