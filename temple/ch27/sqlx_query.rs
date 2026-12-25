//! 样例：单条查询 + 可选结果（第 27.4.2 节）
//! 运行：cargo run -p ch27 --bin sqlx_query
//! 说明：fetch_optional 查不到返回 None 而不是报错；?+bind 防注入。
//!       还演示按作者查列表（实战任务 4）。

use sqlx::FromRow;
use sqlx::sqlite::SqlitePool;

#[derive(Debug, FromRow)]
struct Book {
    #[allow(dead_code)]
    id: i64,
    title: String,
    #[allow(dead_code)]
    author: String,
    year: i64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    sqlx::query(
        "CREATE TABLE books (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            title  TEXT NOT NULL,
            author TEXT NOT NULL,
            year   INTEGER
        )",
    )
    .execute(&pool)
    .await?;

    sqlx::query("INSERT INTO books (title, author, year) VALUES (?, ?, ?)")
        .bind("Rust 实战")
        .bind("alice")
        .bind(2024)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO books (title, author, year) VALUES (?, ?, ?)")
        .bind("并发编程")
        .bind("bob")
        .bind(2023)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO books (title, author, year) VALUES (?, ?, ?)")
        .bind("Rust 进阶")
        .bind("alice")
        .bind(2025)
        .execute(&pool)
        .await?;

    // 单条 + Optional：查到则 Some
    let book = sqlx::query_as::<_, Book>("SELECT id, title, author, year FROM books WHERE id = ?")
        .bind(1)
        .fetch_optional(&pool)
        .await?;
    assert!(book.is_some());
    assert_eq!(book.unwrap().title, "Rust 实战");

    // 查不到 → None，不报错
    let missing = sqlx::query_as::<_, Book>(
        "SELECT id, title, author, year FROM books WHERE id = ?",
    )
    .bind(999)
    .fetch_optional(&pool)
    .await?;
    assert!(missing.is_none());

    // 按作者查列表（实战任务 4：WHERE author = ?）
    let by_author = sqlx::query_as::<_, Book>(
        "SELECT id, title, author, year FROM books WHERE author = ?",
    )
    .bind("alice")
    .fetch_all(&pool)
    .await?;
    assert_eq!(by_author.len(), 2);
    let years: Vec<i64> = by_author.iter().map(|b| b.year).collect();
    assert!(years.contains(&2024) && years.contains(&2025));

    println!("sqlx_query 样例运行通过（fetch_optional + WHERE 防注入全部正确）");
    Ok(())
}