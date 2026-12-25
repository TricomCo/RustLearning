# 第 26 章 · Web 服务入门：Axum 路由与请求处理

> **本章目标**：搭建第一个 Rust Web 服务——用当今最热门的框架 Axum 实现 REST API，掌握 route、handler、请求提取器（Extractor）三大件。
> 学完你将能：启动 HTTP 服务；响应 GET/POST；从路径/查询/JSON 体提取参数；返回 JSON；组织路由分层。

---

## 26.1 为什么选 Axum

| 框架 | 特点 |
|------|------|
| Axum | 生态新星,基于 tokio/tower,提取器全,社区增长快 |
| Actix-web | 成熟老牌,性能标杆,但抽象较厚 |
| Rocket | 宏驱动,上手快,生态稍小 |
| warp | 组合子风格,类型复杂 |

本书选 **Axum**：官方愿景是"作为 tower 生态的模块化 Web 框架",与 tokio 同门,文档友好,异步天然。

---

## 26.2 第一个服务：Hello, HTTP!

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
```

```rust
use axum::{routing::get, Router};

async fn hello() -> &'static str {
    "Hello, HTTP!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(hello));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("监听 http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
```

运行 `cargo run` 后访问 `http://127.0.0.1:3000/`：

```text
Hello, HTTP!
```

对照记忆：
- C# Kestrel `app.MapGet("/", () => "hello")`
- Java Spring `@GetMapping("/")`
- Go `http.HandleFunc("/", handler)`
- Python Flask `@app.route("/")`
- **Rust** `axum::routing::get(handler)`

---

## 26.3 请求提取器（Extractor）：参数从哪来

Axum 的 handler 形参只要是实现 `FromRequest` 的类型就能自动填充:

### 26.3.1 路径参数

```rust
use axum::extract::Path;

async fn user_by_id(Path(id): Path<u32>) -> String {
    format!("查询用户 #{id}")
}

// GET /users/42  → "查询用户 #42"

// 多参数用结构体
use serde::Deserialize;
#[derive(Deserialize)]
struct PathParams { user_id: u32, post_id: u32 }

async fn show_post(Path(p): Path<PathParams>) -> String {
    format!("post/{}/{}", p.user_id, p.post_id)
}
// GET /posts/3/7
```

### 26.3.2 查询字符串

```rust
use axum::extract::Query;
use serde::Deserialize;

#[derive(Deserialize)]
struct SearchParams { q: String, page: Option<u32> }

async fn search(Query(p): Query<SearchParams>) -> String {
    let page = p.page.unwrap_or(1);
    format!("搜索 {}, 第 {page} 页", p.q)
}
// GET /search?q=rust&page=2
```

### 26.3.3 JSON Body

```rust
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct CreateUser { name: String, email: String }

async fn create_user(Json(body): Json<CreateUser>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "id": 1,
        "name": body.name,
        "email": body.email,
        "status": "created"
    }))
}
// POST /users  {"name":"alice","email":"a@b.c"}
```

### 26.3.4 提取器一览

| 提取器 | 来源 | 例 |
|--------|------|----|
| `Path<T>` | 路径 | `/users/{id}`（axum 0.8 用花括号，0.7 及以前是 `:id`） |
| `Query<T>` | `?a=1&b=2` | 搜索/过滤 |
| `Json<T>` | JSON body | 创建/更新 |
| `HeaderMap` | 请求头 | 鉴权头 |
| `State<S>` | 共享状态 | 数据库池(下章) |

---

## 26.4 返回 JSON 与状态码

```rust
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T> { code: u32, data: T, message: String }

impl<T: Serialize> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self { code: 0, data, message: "ok".into() }
    }
}

async fn api_ok() -> impl IntoResponse {
    (StatusCode::OK, Json(ApiResponse::ok("欢迎")))
}

// 错误响应: 404
async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "资源不存在"})))
}
```

> 💡 `(StatusCode, Json<T>)` 元组即 `IntoResponse`——返回时自由组合。

---

## 26.5 路由分层

### 26.5.1 同路径多方法

```rust
// ⚠️ 依赖上文定义的 handler / Router 组装，不能单独编译。
use axum::routing::{get, post};

Router::new()
    .route("/users", get(list_users).post(create_user));
```

### 26.5.2 嵌套路由

```rust
// ⚠️ 依赖上文定义的 handler / Router 组装，不能单独编译。
fn users_router() -> Router {
    Router::new()
        .route("/", get(list_users))
        .route("/{id}", get(get_user).put(update_user).delete(delete_user))
}

fn main_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .nest("/users", users_router())      // /users , /users/123
        .nest("/posts", posts_router())
}
```

### 26.5.3 组织原则：一域一 Router，最后 nest / merge

用 `nest` 组织功能域,每域一个 Router,最终 merge。这是中型项目的主流排布。

---

## 26.6 完整 CRUD 骨架(内存版)

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, Json, Router, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct Todo { id: u32, title: String, done: bool }

type SharedTodos = Arc<Mutex<HashMap<u32, Todo>>>;

async fn list(State(store): State<SharedTodos>) -> impl IntoResponse {
    let guard = store.lock().unwrap();
    let items: Vec<Todo> = guard.values().cloned().collect();
    Json(items)
}

#[derive(Deserialize)]
struct CreateTodo { title: String }

async fn create(State(store): State<SharedTodos>, Json(input): Json<CreateTodo>) -> impl IntoResponse {
    let mut guard = store.lock().unwrap();
    let id = guard.len() as u32 + 1;                 // 内存版：拿长度当自增 id
    let todo = Todo { id, title: input.title, done: false };
    guard.insert(id, todo.clone());
    (StatusCode::CREATED, Json(todo))
}

fn app() -> Router {
    Router::new()
        .route("/todos", get(list).post(create))
        .with_state(Arc::new(Mutex::new(HashMap::new())))
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app()).await.unwrap();
}
```

> 状态用 `Arc<Mutex<...>>`（也可用 `Arc<RwLock>`），传给 `State` 提取器即可在各 handler 间共享。这就是把第 22-24 章知识在 Web 里变现。

---

## 🎯 本章实战 + 验收标准

**任务：图书 API（内存版）**

```rust
// 1. GET /books → 列表
// 2. GET /books/{id} → 单本 (无则 404)
// 3. POST /books → 新增 (JSON: {title, author})
// 4. DELETE /books/{id} → 删除
// 5. PUT /books/{id} → 更新
```

**验收标准**
1. 用 curl / Postman / 浏览器测试全部端点。
2. 404 与 200 的返回能区分。
3. 路径参数 + JSON body 都被正确提取。
4. 说清 `State` 提取器的原理（对应第 24 章的共享状态）。

```bash
# 测试命令示例
curl http://127.0.0.1:3000/books
curl -X POST http://127.0.0.1:3000/books -H "Content-Type: application/json" -d '{"title":"Rust进阶","author":"alice"}'
curl http://127.0.0.1:3000/books/1
```

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 提取器顺序放错 | 编译错误 `the trait bound ... is not satisfied` | 消费 body 的提取器（如 `Json`）**只能放最后一个**，其余用 `FromRequestParts` 类 |
| Json 反序列化失败 | 422/400 | 看字段是否匹配/可选 web 用 Option |
| Path 多参 | 需结构体 | `Path<PathParams>` |
| State 类型不匹配 | type mismatch | with_state 里包一致类型 |
| 端口被占 | bind 失败 | 换端口/终结旧进程 |

---

## 本章小结

- Axum = route + handler + extractor 三大元素;基于 tokio。
- 提取器:Path/Query/Json/State 覆盖 90% 需求。
- 返回 (StatusCode, Json) 组合灵活;嵌套路由组织功能域。
- 共享状态 `Arc<Mutex<...>>` 通过 State 在 handler 间分发。

**进阶阅读**
- axum 官方 examples 仓库
- tower 中间件教程

---

## 📁 本章可运行样例索引（temple/ch26）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch26 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `hello_http.rs` | 第一个 Axum 服务 —— Hello, HTTP!（第 26.2 节） | `cargo run -p ch26 --bin hello_http` |
| `extractors.rs` | 请求提取器 —— Path / Query / Json（第 26.3 节） | `cargo run -p ch26 --bin extractors` |
| `json_response.rs` | 返回 JSON 与状态码（第 26.4 节） | `cargo run -p ch26 --bin json_response` |
| `nested_routes.rs` | 路由分层 —— 同路径多方法 + nest 嵌套路由（第 26.5 节） | `cargo run -p ch26 --bin nested_routes` |
| `books_api.rs` | 实战 —— 内存版图书 CRUD API（第 26.6 节 + 本章实战） | `cargo run -p ch26 --bin books_api` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`delete_user()`, `get_book()`, `get_user()`, `health()`, `list_users()`, `update()`, `update_user()`
- 结构体：`Book`, `NewBook`
- 枚举：—
- trait：—


## ✅ 本章自测

1. 提取器本质是什么 trait?（→26.3）
2. 为什么 (StatusCode, Json) 能直接返回?（→26.4）
3. nest 与 route 的关系?（→26.5）
4. State 与 Arc<Mutex> 组合的意义?（→26.6/24章）