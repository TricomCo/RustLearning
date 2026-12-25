//! 业务层：商品 CRUD + 出库（事务防超卖）+ 低库存预警（第 29.6/29.7 节）

use crate::models::{CreateProduct, Product, SellReq};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde_json::json;

use crate::auth::{AppState, AuthUser};

/// 商品列表
pub async fn list(
    _user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Product>>, StatusCode> {
    let items = sqlx::query_as::<_, Product>(
        "SELECT id, name, sku, price, stock FROM products ORDER BY id",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(items))
}

/// 新增商品
pub async fn create(
    _user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateProduct>,
) -> Result<impl axum::response::IntoResponse, StatusCode> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO products (name, sku, price, stock) VALUES (?, ?, ?, ?) RETURNING id")
            .bind(&body.name)
            .bind(&body.sku)
            .bind(body.price)
            .bind(body.stock)
            .fetch_one(&state.pool)
            .await
            .map_err(|_| StatusCode::CONFLICT)?; // sku 重复 → 409
    Ok((StatusCode::CREATED, Json(json!({ "id": row.0 }))))
}

/// 商品详情
pub async fn get(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Product>, StatusCode> {
    let item = sqlx::query_as::<_, Product>(
        "SELECT id, name, sku, price, stock FROM products WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(item))
}

/// 删除商品：优先检查关联销售记录，防止孤儿数据
pub async fn delete(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    let sold: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sales WHERE product_id = ?",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if sold.0 > 0 {
        return Err(StatusCode::CONFLICT); // 有销售记录不可删
    }
    let r = sqlx::query("DELETE FROM products WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if r.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// 出库：事务内【条件更新扣库存 + 记账】，防超卖、保原子（第 29.6 核心）
pub async fn sell(
    _user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<SellReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if body.qty <= 0 {
        return Err(StatusCode::CONFLICT);
    }
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 1. 读取价格（事务内锁定库存一致性）
    let row = sqlx::query_as::<_, (f64,)>("SELECT price FROM products WHERE id = ?")
        .bind(body.product_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // 2. 条件更新：stock >= ? 防超卖
    let result = sqlx::query(
        "UPDATE products SET stock = stock - ? WHERE id = ? AND stock >= ?",
    )
    .bind(body.qty)
    .bind(body.product_id)
    .bind(body.qty)
    .execute(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if result.rows_affected() == 0 {
        tx.rollback().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        return Err(StatusCode::CONFLICT); // 库存不足
    }

    // 3. 记账
    sqlx::query("INSERT INTO sales (product_id, qty, price_at) VALUES (?, ?, ?)")
        .bind(body.product_id)
        .bind(body.qty)
        .bind(row.0)
        .execute(&mut *tx)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 4. 提交（原子：要么都成功，要么都不变）
    tx.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({ "ok": true, "sold_qty": body.qty, "price_at": row.0 })))
}

/// 低库存预警：stock < 10 升序（第 29.7 节）
pub async fn low_stock(
    _user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Product>>, StatusCode> {
    let items = sqlx::query_as::<_, Product>(
        "SELECT id, name, sku, price, stock FROM products WHERE stock < 10 ORDER BY stock ASC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(items))
}