//! 样例：综合实战 —— 完整进销存 API 全链路验证（第 29 章目标）
//! 运行：cargo run -p ch29 --bin inventory_api
//! 说明：把 db/auth/store 全部焊进一个 Router，用 oneshot 内存请求模拟
//!       curl 完整链路：注册→登录→建商品→出库→预警→鉴权拒绝。

use axum::{http::StatusCode, routing::get, Router};
use ch29::auth::AppState;
use ch29::{auth::register, db, store};
use tower::ServiceExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = db::connect("sqlite::memory:").await?;
    db::init(&pool).await?;
    let state = AppState { pool };

    let app = Router::new()
        .route("/api/auth/register", axum::routing::post(register))
        .route("/api/auth/login", axum::routing::post(ch29::auth::login))
        .route("/api/products", get(store::list).post(store::create))
        .route(
            "/api/products/{id}",
            get(store::get).delete(store::delete),
        )
        .route("/api/sell", axum::routing::post(store::sell))
        .route("/api/low-stock", get(store::low_stock))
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

    // 1. 注册 + 登录拿 token
    let (s, _) = send(
        &app,
        "POST",
        "/api/auth/register",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    assert!(s.is_success());
    let (s, body) = send(
        &app,
        "POST",
        "/api/auth/login",
        Some(r#"{"username":"boss","password":"123456"}"#),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token = serde_json::from_str::<serde_json::Value>(&body)?["token"]
        .as_str()
        .unwrap()
        .to_string();

    // 2. 建商品（两个）
    let (s, _) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"螺丝","sku":"SC01","price":0.5,"stock":100}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, _) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"轴承","sku":"BEA01","price":20.0,"stock":3}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    // 3. 出库
    let (s, body) = send(
        &app,
        "POST",
        "/api/sell",
        Some(r#"{"product_id":1,"qty":5}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(v["ok"], true);

    // 4. 低库存预警：轴承 stock=3 < 10 应上榜
    let (s, body) = send(&app, "GET", "/api/low-stock", None, Some(&token)).await;
    assert_eq!(s, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_str(&body)?;
    let skus: Vec<String> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["sku"].as_str().unwrap().to_string())
        .collect();
    assert!(
        skus.contains(&"BEA01".to_string()),
        "低库存预警应包含轴承，实际 {skus:?}"
    );

    // 5. 鉴权拒绝：无 token / 坏 token 访问商品接口 → 401
    let (s, _) = send(&app, "GET", "/api/products", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = send(
        &app,
        "GET",
        "/api/products",
        None,
        Some("bad.token.here"),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // 6. 超卖 → 409
    let (s, _) = send(
        &app,
        "POST",
        "/api/sell",
        Some(r#"{"product_id":2,"qty":99}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    println!("inventory_api 样例运行通过（登录/CRUD/出库/预警/鉴权/超卖 全链路正确）");
    Ok(())
}