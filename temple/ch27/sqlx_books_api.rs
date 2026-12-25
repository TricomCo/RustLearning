//! 样例：实战 —— SQLite 持久化图书 API（第 27.6 节 + 本章实战）
//! 运行：cargo run -p ch27 --bin sqlx_books_api
//! 说明：State<SqlitePool> 注入，全链路异步查库；CRUD 全部落库（内存库演示流程，
//!       换成 sqlite://books.db?mode=rwc 即持久化）。oneshot 内存请求验证各端点。

use axum::{
    extract::{Path, State},
    http::{Request as HttpReq, StatusCode},
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, sqlite::SqlitePool};
use tower::ServiceExt;

type DbPool = SqlitePool;

#[derive(Debug, Clone, Serialize, FromRow)]
struct Book {
    id: i64,
    title: String,
    author: String,
    year: i64,
}

#[derive(Deserialize)]
struct BookInput {
    title: String,
    author: String,
    year: i64,
}

async fn init(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS books (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            title  TEXT NOT NULL,
            author TEXT NOT NULL,
            year   INTEGER
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn list(State(pool): State<DbPool>) -> Result<Json<Vec<Book>>, StatusCode> {
    let books =
        sqlx::query_as::<_, Book>("SELECT id, title, author, year FROM books")
            .fetch_all(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(books))
}

async fn get_one(State(pool): State<DbPool>, Path(id): Path<i64>) -> impl IntoResponse {
    let book = sqlx::query_as::<_, Book>(
        "SELECT id, title, author, year FROM books WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    match book {
        Some(b) => Ok(Json(b)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn create(
    State(pool): State<DbPool>,
    Json(input): Json<BookInput>,
) -> Result<(StatusCode, Json<Book>), StatusCode> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO books (title, author, year) VALUES (?, ?, ?) RETURNING id")
            .bind(&input.title)
            .bind(&input.author)
            .bind(input.year)
            .fetch_one(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let book = sqlx::query_as::<_, Book>(
        "SELECT id, title, author, year FROM books WHERE id = ?",
    )
    .bind(row.0)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((StatusCode::CREATED, Json(book)))
}

async fn update(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(input): Json<BookInput>,
) -> Result<Json<Book>, StatusCode> {
    let r = sqlx::query("UPDATE books SET title = ?, author = ?, year = ? WHERE id = ?")
        .bind(&input.title)
        .bind(&input.author)
        .bind(input.year)
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if r.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    let book = sqlx::query_as::<_, Book>(
        "SELECT id, title, author, year FROM books WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(book))
}

async fn delete(State(pool): State<DbPool>, Path(id): Path<i64>) -> StatusCode {
    let r = sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await;
    match r {
        Ok(r) if r.rows_affected() > 0 => StatusCode::NO_CONTENT,
        _ => StatusCode::NOT_FOUND,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = DbPool::connect("sqlite::memory:").await?;
    init(&pool).await?;

    let app = Router::new()
        .route("/books", get(list).post(create))
        .route("/books/{id}", get(get_one).put(update).delete(delete))
        .with_state(pool);

    async fn ask(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
    ) -> (StatusCode, String) {
        let req = HttpReq::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.unwrap_or("").to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    // POST 创建
    let (s, body) = ask(
        &app,
        "POST",
        "/books",
        Some(r#"{"title":"Rust 实战","author":"alice","year":2024}"#),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["id"], 1);
    let (s, _) = ask(
        &app,
        "POST",
        "/books",
        Some(r#"{"title":"并发编程","author":"bob","year":2023}"#),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    // GET 列表
    let (s, body) = ask(&app, "GET", "/books", None).await;
    assert_eq!(s, StatusCode::OK);
    let list: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 2);

    // GET 单个
    let (s, body) = ask(&app, "GET", "/books/1", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["title"], "Rust 实战");
    let (s, _) = ask(&app, "GET", "/books/999", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // PUT 更新
    let (s, body) = ask(
        &app,
        "PUT",
        "/books/1",
        Some(r#"{"title":"Rust 实战(第2版)","author":"alice","year":2025}"#),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["year"], 2025);

    // DELETE 删除
    let (s, _) = ask(&app, "DELETE", "/books/2", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = ask(&app, "GET", "/books/2", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    println!("sqlx_books_api 样例运行通过（CRUD 全部落库 + 404 语义正确）");
    Ok(())
}