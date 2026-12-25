//! 模型层：结构体（FromRow + Serialize/Deserialize）（第 29.4 节）

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub price: f64,
    pub stock: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub sku: String,
    pub price: f64,
    pub stock: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Sale {
    pub id: i64,
    pub product_id: i64,
    pub qty: i64,
    pub price_at: f64,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SellReq {
    pub product_id: i64,
    pub qty: i64,
}

#[derive(Debug, Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub password: String,
}