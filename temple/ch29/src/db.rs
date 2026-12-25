//! 数据层：连接池 + 建表迁移（第 29.3 节）

use anyhow::Result;
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

/// 创建连接池：数据库文件不存在时自动创建（mode=rwc）
pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    Ok(SqlitePoolOptions::new()
        .max_connections(5)
        .min_connections(1)
        .connect(database_url)
        .await?)
}

/// 建表迁移：幂等，可重复执行
pub async fn init(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            username   TEXT UNIQUE NOT NULL,
            pass_hash  TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS products (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            name   TEXT NOT NULL,
            sku    TEXT UNIQUE NOT NULL,
            price  REAL NOT NULL,
            stock  INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sales (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            product_id INTEGER NOT NULL,
            qty        INTEGER NOT NULL,
            price_at   REAL NOT NULL,
            created_at TEXT DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}