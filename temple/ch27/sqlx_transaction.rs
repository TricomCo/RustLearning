//! 样例：事务处理 —— 批量操作原子性（第 27.7 节）
//! 运行：cargo run -p ch27 --bin sqlx_transaction
//! 说明：事务 = 数据库层"临界区"：多步写要么全成功要么全回滚。
//!       本样例演示"批量插入中途故意失败 → 整个事务回滚"。

use sqlx::sqlite::SqlitePool;
use sqlx::{Error, FromRow};

#[derive(Debug, FromRow)]
struct Item {
    #[allow(dead_code)]
    id: i64,
    name: String,
}

async fn init(pool: &SqlitePool) -> Result<(), Error> {
    sqlx::query("CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL)")
        .execute(pool)
        .await?;
    Ok(())
}

/// 批量插入：names 里含空串时抛错 → 整个事务回滚（前面的插入也被撤销）
async fn batch_insert(pool: &SqlitePool, names: &[&str]) -> Result<(), Error> {
    let mut tx = pool.begin().await?;
    for name in names {
        if name.is_empty() {
            // 模拟中途失败：回滚所有已插入的行
            Err(Error::Protocol("空名字拒绝写入，回滚".into()))?;
        }
        sqlx::query("INSERT INTO items (name) VALUES (?)")
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init(&pool).await?;

    // 1) 正常批量插入：全部成功
    batch_insert(&pool, &["甲", "乙", "丙"]).await?;
    let all: Vec<Item> = sqlx::query_as::<_, Item>("SELECT id, name FROM items")
        .fetch_all(&pool)
        .await?;
    assert_eq!(all.len(), 3);

    // 2) 中途失败：整个事务回滚，数据集保持 3 条
    let r = batch_insert(&pool, &["丁", "", "戊"]).await;
    assert!(r.is_err(), "批量插入含空名应失败");
    let after: Vec<Item> = sqlx::query_as::<_, Item>("SELECT id, name FROM items")
        .fetch_all(&pool)
        .await?;
    assert_eq!(after.len(), 3, "事务回滚后不应有“丁”混入");
    let names: Vec<String> = after.iter().map(|i| i.name.clone()).collect();
    assert!(!names.contains(&"丁".to_string()), "“丁”应被回滚");

    println!("sqlx_transaction 样例运行通过（失败批次整体回滚，数据一致性保持）");
    Ok(())
}