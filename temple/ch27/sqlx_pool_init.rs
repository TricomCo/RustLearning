//! 样例：连接池与建表迁移（第 27.2~27.3 节）
//! 运行：cargo run -p ch27 --bin sqlx_pool_init
//! 说明：使用内存数据库（sqlite::memory:）避免污染工作区；
//!       SqlitePoolOptions 可配置最大连接数；init 负责建表迁移。

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

/// 创建连接池；换成文件库即 `sqlite://todos.db?mode=rwc`（不存在则创建）
async fn connect() -> Result<SqlitePool, sqlx::Error> {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite::memory:") // 内存库，进程结束自动消失
        .await
}

/// 建表迁移：IF NOT EXISTS 保证幂等
async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todos (
            id      INTEGER PRIMARY KEY AUTOINCREMENT,
            title   TEXT NOT NULL,
            done    INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = connect().await?;
    init(&pool).await?;

    // 重复 init 也安全（幂等）
    init(&pool).await?;
    println!("sqlx_pool_init 样例运行通过（连接池建表成功且幂等）");
    Ok(())
}