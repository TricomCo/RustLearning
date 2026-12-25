//! 样例：CRUD —— 插入 / 查询 / 更新 / 删除（第 27.4~27.5 节）
//! 运行：cargo run -p ch27 --bin sqlx_crud
//! 说明：query_as + FromRow 把行映射成结构体；? 占位符 + bind 防 SQL 注入；
//!       用内存 SQLite + 每样例独立连接，自动验证全流程。

use sqlx::FromRow;
use sqlx::sqlite::SqlitePool;

#[derive(Debug, FromRow)]
struct Todo {
    id: i64,
    title: String,
    done: bool,
}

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

async fn create(pool: &SqlitePool, title: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO todos (title) VALUES (?) RETURNING id")
            .bind(title)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

async fn list_all(pool: &SqlitePool) -> Result<Vec<Todo>, sqlx::Error> {
    let todos = sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos")
        .fetch_all(pool)
        .await?;
    Ok(todos)
}

async fn set_done(pool: &SqlitePool, id: i64, done: bool) -> Result<(), sqlx::Error> {
    let done = done as i64; // bool → SQLite 0/1
    sqlx::query("UPDATE todos SET done = ? WHERE id = ?")
        .bind(done)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn delete(pool: &SqlitePool, id: i64) -> Result<u64, sqlx::Error> {
    let r = sqlx::query("DELETE FROM todos WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(r.rows_affected())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init(&pool).await?;

    // 插入两条
    let id1 = create(&pool, "学 Rust").await?;
    let id2 = create(&pool, "写样例").await?;
    assert_ne!(id1, id2);

    // 列表
    let all = list_all(&pool).await?;
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].title, "学 Rust");
    assert!(!all[0].done);

    // 更新
    set_done(&pool, id1, true).await?;
    let all2 = list_all(&pool).await?;
    assert!(all2.iter().find(|t| t.id == id1).unwrap().done);

    // 删除
    let affected = delete(&pool, id2).await?;
    assert_eq!(affected, 1);
    assert_eq!(list_all(&pool).await?.len(), 1);

    println!("sqlx_crud 样例运行通过（增删改查 + 行映射全部正确）");
    Ok(())
}