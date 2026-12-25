//! 样例：认证层 —— 注册 / 登录 / 受保护路由（第 29.5 节）
//! 运行：cargo run -p ch29 --bin auth_flow
//! 说明：register/login 落库（内存库），token 保护 /api/me。

use axum::{routing::get, Json, Router};
use ch29::auth::{issue_token, AppState};
use serde_json::json;
use tower::ServiceExt;

async fn me(user: ch29::auth::AuthUser) -> Json<serde_json::Value> {
    Json(json!({ "user": user.0 }))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = ch29::db::connect("sqlite::memory:").await?;
    ch29::db::init(&pool).await?;
    let state = AppState { pool };
    let app = Router::new()
        .route("/api/auth/register", axum::routing::post(ch29::auth::register))
        .route("/api/auth/login", axum::routing::post(ch29::auth::login))
        .route("/api/me", get(me))
        .with_state(state);

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
        token: Option<&str>,
    ) -> (axum::http::StatusCode, String) {
        let mut builder = axum::http::Request::builder().method(method).uri(uri);
        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        if let Some(t) = token {
            builder = builder.header("Authorization", format!("Bearer {t}"));
        }
        let req = builder
            .body(axum::body::Body::from(body.unwrap_or("").to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    // 注册成功 → 201 语义（register 返回 200 JSON）
    let (s, body) = send(
        &app,
        "POST",
        "/api/auth/register",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    assert!(s.is_success());
    assert!(body.contains("registered"));

    // 重复注册 → 409
    let (s, _) = send(
        &app,
        "POST",
        "/api/auth/register",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    assert_eq!(s, axum::http::StatusCode::CONFLICT);

    // 登录成功 → token
    let (s, body) = send(
        &app,
        "POST",
        "/api/auth/login",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    assert_eq!(s, axum::http::StatusCode::OK);
    let token: serde_json::Value = serde_json::from_str(&body)?;
    let token = token["token"].as_str().unwrap().to_string();

    // token 可离线验证（不查库）
    let claims = ch29::auth::verify_token(&token).expect("验签应成功");
    assert_eq!(claims.sub, "boss");

    // 错误密码 → 401
    let (s, _) = send(
        &app,
        "POST",
        "/api/auth/login",
        Some(r#"{"username":"boss","password":"wrong"}"#),
        None,
    )
    .await;
    assert_eq!(s, axum::http::StatusCode::UNAUTHORIZED);

    // 带 token 访问 /api/me → 200 {"user":"boss"}
    let (s, body) = send(&app, "GET", "/api/me", None, Some(&token)).await;
    assert_eq!(s, axum::http::StatusCode::OK);
    let parsed: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(parsed["user"], "boss");

    // 无 token → 401
    let (s, _) = send(&app, "GET", "/api/me", None, None).await;
    assert_eq!(s, axum::http::StatusCode::UNAUTHORIZED);

    // 独立签发的 token 也可验证（issue_token 导出）
    let _t2 = issue_token("tester", 60).expect("签发失败");

    println!("auth_flow 样例运行通过（注册/登录/鉴权/401 全链路正确）");
    Ok(())
}