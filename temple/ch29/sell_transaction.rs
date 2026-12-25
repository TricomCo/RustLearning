//! 样例：出库 —— 事务 + 条件更新防超卖（第 29.6 节核心）
//! 运行：cargo run -p ch29 --bin sell_transaction
//! 说明：扣库存与记账在同一事务；stock >= ? 条件更新保证并发安全防超卖；
//!       库存不足 → 409 且数据库不变；有销售记录的商品不可删除。

use axum::{http::StatusCode, routing::get, Router};
use ch29::auth::{register, AppState};
use tower::ServiceExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = ch29::db::connect("sqlite::memory:").await?;
    ch29::db::init(&pool).await?;
    let state = AppState { pool };
    let app = Router::new()
        .route("/api/auth/register", axum::routing::post(register))
        .route("/api/auth/login", axum::routing::post(ch29::auth::login))
        .route("/api/products", axum::routing::post(ch29::store::create))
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

    // 准备数据：注册登录 + 建一个只有 10 件库存的商品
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

    let (s, body) = send(
        &app,
        "POST",
        "/api/products",
        Some(r#"{"name":"限量品","sku":"LIM01","price":199.0,"stock":10}"#),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let pid: i64 = serde_json::from_str::<serde_json::Value>(&body)?["id"]
        .as_i64()
        .unwrap();

    // 1) 正常出库 4 件 → 200，库存剩 6
    let (s, _) = send(
        &app,
        "POST",
        "/api/sell",
        Some(&format!(r#"{{"product_id":{pid},"qty":4}}"#)),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "正常出库应 200");
    let (_, body) = send(&app, "GET", &format!("/api/products/{pid}"), None, Some(&token)).await;
    let stock: i64 = serde_json::from_str::<serde_json::Value>(&body)?["stock"]
        .as_i64()
        .unwrap();
    assert_eq!(stock, 6, "4 件出库后库存应为 6");

    // 2) 超卖 7 件（>库存 6）→ 409，且库存不变（事务回滚）
    let (s, _) = send(
        &app,
        "POST",
        "/api/sell",
        Some(&format!(r#"{{"product_id":{pid},"qty":7}}"#)),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "超卖必须 409");
    let (_, body) = send(&app, "GET", &format!("/api/products/{pid}"), None, Some(&token)).await;
    let stock: i64 = serde_json::from_str::<serde_json::Value>(&body)?["stock"]
        .as_i64()
        .unwrap();
    assert_eq!(stock, 6, "超卖回滚后库存必须仍是 6");

    // 3) qty<=0 → 409 拒绝
    let (s, _) = send(
        &app,
        "POST",
        "/api/sell",
        Some(&format!(r#"{{"product_id":{pid},"qty":0}}"#)),
        Some(&token),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // 4) 有销售记录的商品不可删除 → 409
    let (s, _) = send(&app, "DELETE", &format!("/api/products/{pid}"), None, Some(&token)).await;
    assert_eq!(s, StatusCode::CONFLICT, "有销售记录不可删除");

    // 5) 低库存预警：stock=6 < 10 应出现在预警列表（还有 LIM01）
    let (s, body) = send(&app, "GET", "/api/low-stock", None, Some(&token)).await;
    assert_eq!(s, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_str(&body)?;
    assert!(!list.as_array().unwrap().is_empty());
    assert_eq!(list.as_array().unwrap()[0]["sku"], "LIM01");

    println!("sell_transaction 样例运行通过（正常出库/防超卖/事务回滚/预警全部正确）");
    Ok(())
}