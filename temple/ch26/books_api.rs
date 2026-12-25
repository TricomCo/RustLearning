//! 样例：实战 —— 内存版图书 CRUD API（第 26.6 节 + 本章实战）
//! 运行：cargo run -p ch26 --bin books_api
//! 说明：State<Arc<Mutex<HashMap>>> 在各 handler 间共享；覆盖 GET/POST/PUT/DELETE 全部端点。

use axum::{
    extract::{Path, State},
    http::{Request, StatusCode},
    response::{IntoResponse, Json},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Book {
    id: u32,
    title: String,
    author: String,
}

#[derive(Deserialize)]
struct NewBook {
    title: String,
    author: String,
}

type SharedBooks = Arc<Mutex<HashMap<u32, Book>>>;

async fn list(State(store): State<SharedBooks>) -> impl IntoResponse {
    let guard = store.lock().unwrap();
    let items: Vec<Book> = guard.values().cloned().collect();
    (StatusCode::OK, Json(items))
}

async fn get_book(State(store): State<SharedBooks>, Path(id): Path<u32>) -> impl IntoResponse {
    let guard = store.lock().unwrap();
    match guard.get(&id) {
        Some(b) => (StatusCode::OK, Json(b.clone())).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "资源不存在"})),
        )
            .into_response(),
    }
}

async fn create(State(store): State<SharedBooks>, Json(input): Json<NewBook>) -> impl IntoResponse {
    let mut guard = store.lock().unwrap();
    let id = guard.values().map(|b| b.id).max().unwrap_or(0) + 1;
    let book = Book {
        id,
        title: input.title,
        author: input.author,
    };
    guard.insert(id, book.clone());
    (StatusCode::CREATED, Json(book))
}

async fn update(
    State(store): State<SharedBooks>,
    Path(id): Path<u32>,
    Json(input): Json<NewBook>,
) -> impl IntoResponse {
    let mut guard = store.lock().unwrap();
    match guard.get_mut(&id) {
        Some(b) => {
            b.title = input.title;
            b.author = input.author;
            (StatusCode::OK, Json(b.clone())).into_response()
        }
        None => (StatusCode::NOT_FOUND, Json(json!({"error": "资源不存在"}))).into_response(),
    }
}

async fn delete(State(store): State<SharedBooks>, Path(id): Path<u32>) -> impl IntoResponse {
    let mut guard = store.lock().unwrap();
    if guard.remove(&id).is_some() {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (StatusCode::NOT_FOUND, Json(json!({"error": "资源不存在"}))).into_response()
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/books", get(list).post(create))
        .route("/books/{id}", get(get_book).put(update).delete(delete))
        .with_state(Arc::new(Mutex::new(HashMap::new())));

    async fn ask(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
    ) -> (StatusCode, String) {
        let req = Request::builder()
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

    // 1. 创建两本书
    let (s, body) = ask(&app, "POST", "/books", Some(r#"{"title":"Rust进阶","author":"alice"}"#)).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["id"], 1);

    let (s, _) = ask(&app, "POST", "/books", Some(r#"{"title":"并发编程","author":"bob"}"#)).await;
    assert_eq!(s, StatusCode::CREATED);

    // 2. 列表应有 2 本
    let (_s, body) = ask(&app, "GET", "/books", None).await;
    let list: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 2);

    // 3. 单本存在 / 404
    let (s, body) = ask(&app, "GET", "/books/1", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["title"], "Rust进阶");

    let (s, _) = ask(&app, "GET", "/books/99", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // 4. 更新
    let (s, body) = ask(&app, "PUT", "/books/1", Some(r#"{"title":"Rust实战","author":"alice"}"#)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["title"], "Rust实战");

    // 5. 删除
    let (s, _) = ask(&app, "DELETE", "/books/1", None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = ask(&app, "GET", "/books/1", None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_s, body) = ask(&app, "GET", "/books", None).await;
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap().as_array().unwrap().len(), 1);

    println!("books_api 样例运行通过（CRUD 全流程 + 404 语义正确）");
}