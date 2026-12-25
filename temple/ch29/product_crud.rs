//! 样例：商品 CRUD —— 受保护路由 + SQLite 落库（第 29.6 节）
//! 运行：cargo run -p ch29 --bin product_crud
//! 说明：需要 Bearer token 才能操作；sku 唯一约束冲突 → 409；
//!       删除已有销售记录的商品 → 409（防孤儿数据）。

use axum::{
    routing::get,
    Router,
};
use ch29::auth::{register, AppState};
use tower::ServiceExt;

use axum::http::StatusCode;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = ch29::db::connect("sqlite::memory:").await?;
    ch29::db::init(&pool).await?;
    let state = AppState { pool };
    let app = Router::new()
        .route("/api/auth/register", axum::routing::post(register))
        .route("/api/auth/login", axum::routing::post(ch29::auth::login))
        .route("/api/products", get(ch29::store::list).post(ch29::store::create))
        .route("/api/products/{id}", get(ch29::store::get).delete(ch29::store::delete))
        .route("/api/sell", axum::routing::post(ch29::store::sell))
        .route("/api/low-stock", get(ch29::store::low_stock))
        .with_state(state);

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
        token: Option<&str>,
    ) -> (StatusCode, String) {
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

    // 注册 + 登录拿 token
    let _ = send(
        &app,
        "POST",
        "/api/auth/register",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    let (_, body) = send(
        &app,
        "POST",
        "/api/auth/login",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    let token = serde_json::from_str::<serde_json::Value>(&body)?["token"]
        .as_str()
        .unwrap()
        .to_string();

    // 未带 token 访问商品接口 → 401
    let (s, _) = send(&app, "GET", "/api/products", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "受保护路由必须 401");

    // 新增商品
    let (s, body) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"螺丝","sku":"SC01","price":0.5,"stock":100}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let id1: i64 = serde_json::from_str::<serde_json::Value>(&body)?["id"]
        .as_i64()
        .unwrap();

    let (s, _) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"扳手","sku":"SC02","price":8.0,"stock":50}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    // sku 重复 → 409
    let (s, _) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"螺丝2","sku":"SC01","price":0.6,"stock":99}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "sku 唯一约束冲突应 409");

    // 列表 2 件
    let (s, body) = send(&app, "GET", "/api/products", None, Some(&token)).await;
    assert_eq!(s, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(list.as_array().unwrap().len(), 2);

    // 详情
    let (s, body) = send(&app, "GET", &format!("/api/products/{id1}"), None, Some(&token)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body)?["name"], "螺丝");
    let (s, _) = send(&app, "GET", "/api/products/999", None, Some(&token)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // 删除无销售记录的商品 → 204（这里没有出库过，可以删）
    let (s, _) = send(&app, "DELETE", "/api/products/2", None, Some(&token)).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = send(&app, "GET", "/api/products/2", None, Some(&token)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    println!("product_crud 样例运行通过（鉴权 + CRUD + 409/404/401 语义全部正确）");
    Ok(())
}