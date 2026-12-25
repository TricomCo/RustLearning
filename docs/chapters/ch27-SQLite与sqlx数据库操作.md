# 第 27 章 · 数据库操作：SQLite + sqlx

> **本章目标**：掌握 Rust 数据库开发的行业标准方案——`sqlx`（SQL-querystring 编译期校验、异步、多数据库）。用 SQLite 落地第一个带持久化的 Web API。
> 学完你将能：建表迁移；执行 CRUD（查询/插入/更新/删除）；把查询结果映射到结构体；理解连接池；与前面 Axum 结合。

---

## 27.1 为什么选 sqlx

对比表：

| 方案 | 特点 |
|------|------|
| `sqlx` | **SQL 字符串 + 编译期校验**（可选）、纯 Rust、异步、多库支持 |
| `diesel` | ORM 风格、类型安全映射,但同步/ORM 较重 |
| `sea-orm` | 异步 ORM,更"生态专业" |
| `rusqlite` | SQLite 专用同步 |

本书选 `sqlx`：查询是原生 SQL、不隐藏细节、自然地与 Axum 异步结合,并做到连接池的透明管理,非常适合"Rust 也懂 SQL"的进阶学习者。

> ⚠️ 注意:sqlx 的"编译期校验"是可选 feature,不开启时照常工作；也有运行时 `sqlx::query_as` 版本。本书给离线友好的运行时方案（不开 macros 也能跑）。

---

## 27.2 依赖与连接池

```toml
[dependencies]
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
axum = "0.8"
tower = { version = "0.5", features = ["util"] }
```

```rust
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

async fn connect() -> Result<SqlitePool, sqlx::Error> {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite://todos.db?mode=rwc")   // rwc: 不存在则创建
        .await
}
```

- 连接池复用连接,避免每条 SQL 重连。
- SQLite 是单文件数据库：真·零部署；生产可用 PostgreSQL/MySQL,接口基本一致。

---

## 27.3 建表（迁移）

```rust
async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todos (
            id      INTEGER PRIMARY KEY AUTOINCREMENT,
            title   TEXT NOT NULL,
            done    INTEGER NOT NULL DEFAULT 0
        )"
    ).execute(pool).await?;
    Ok(())
}
```

> 💡 SQLite 的布尔用 0/1 存储;`execute` 用于不返回行集的 DDL/DML。

---

## 27.4 查询映射到结构体

### 27.4.1 手写列→结构体（query_as + FromRow）

```rust
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
struct Todo {
    id: i64,
    title: String,
    done: bool,
}

async fn list_all(pool: &SqlitePool) -> Result<Vec<Todo>, sqlx::Error> {
    let todos = sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos")
        .fetch_all(pool)
        .await?;
    Ok(todos)
}
```

### 27.4.2 单条 + 可选

```rust
// ⚠️ 依赖上文定义的 `Todo` 模型与连接池，不能单独编译。
async fn get_one(pool: &SqlitePool, id: i64) -> Result<Option<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await        // 查不到 → None, 不会报错
}

// 用 ? 占位符 + .bind() 传参 —— 天然防 SQL 注入
```

---

## 27.5 插入、更新、删除

```rust
async fn create(pool: &SqlitePool, title: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO todos (title) VALUES (?) RETURNING id"
    )
    .bind(title)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

async fn set_done(pool: &SqlitePool, id: i64, done: bool) -> Result<(), sqlx::Error> {
    let done = done as i64;                      // bool → SQLite 0/1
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
    Ok(r.rows_affected())                        // 删了几行
}
```

> `?` 占位符 + bind 是所有 sqlx 查询的统一防注入姿势——**永远不要拼 SQL 字符串**。

---

## 27.6 与 Axum 集成：状态=连接池

```rust
use axum::{extract::{Path, State}, http::StatusCode, Json, Router, routing::{get, post}};
use sqlx::sqlite::SqlitePool;

type DbPool = SqlitePool;

#[derive(serde::Deserialize)]
struct CreateReq { title: String }

async fn create_todo(
    State(pool): State<DbPool>,
    Json(body): Json<CreateReq>,
) -> Result<(StatusCode, Json<Todo>), StatusCode> {
    let id = create(&pool, &body.title).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let todo = get_one(&pool, id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok((StatusCode::CREATED, Json(todo)))
}

async fn list_todos(State(pool): State<DbPool>) -> Result<Json<Vec<Todo>>, StatusCode> {
    let todos = list_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(todos))
}

#[derive(serde::Deserialize)]
struct DoneReq { done: bool }

async fn get_one_handler(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Result<Json<Todo>, StatusCode> {
    get_one(&pool, id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn set_done_handler(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
    Json(body): Json<DoneReq>,
) -> Result<StatusCode, StatusCode> {
    set_done(&pool, id, body.done).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_handler(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    delete(&pool, id).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = connect().await?;
    init(&pool).await?;

    let app = Router::new()
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", get(get_one_handler).put(set_done_handler).delete(delete_handler))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

> 💡 关键模式：`State<SqlitePool>` 注入,Handler 内直接 `.await` 查询——全链路异步,一个数据库连接服务多个并发请求。

---

## 27.7 事务处理

多步操作需要原子性时用事务（`transaction`）——要么全成功要么全回滚:

```rust
async fn batch_delete(pool: &SqlitePool, ids: &[i64]) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;              // 开启事务
    let mut total = 0u64;
    for id in ids {
        let r = sqlx::query("DELETE FROM todos WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)                     // ★ 关键：执行器是 &mut *tx，不是 &pool
            .await?;
        total += r.rows_affected();
    }
    tx.commit().await?;                            // 全部成功才提交；中途 `?` 提前返回 → 自动回滚
    Ok(total)
}
```

> ⚠️ 三个易错点：① 事务里的 `execute`/`fetch` 必须接 `&mut *tx`（拿到底层连接），传 `&pool` 就等于**绕过事务**、每条 SQL 各自提交；② `tx` 中途 `?` 抛错时 `Transaction` 的 `Drop` 会回滚，不需要手写 rollback，但**不要**用 `tx.commit()` 之外的路径留下半个事务；③ 事务对象不可 `Clone`，要用就整段包在同一个函数里。

> 对比:事务 ≈ 数据库层的"临界区"——把多步写打包成原子。这是数据一致性处理的主干道。

---

## 🎯 本章实战 + 验收标准

**任务：把第 26 章的"内存图书 API"升级为 SQLite 持久化版**

1. 建 `books` 表（id/title/author/year）。
2. GET /books、GET /books/{id}、POST、PUT、DELETE 全部落库。
3. 重启进程后数据仍在（持久化验证）。
4. 查重名作者列表的查询（WHERE author = ?）。

**验收标准**
1. 能解释连接池作用。
2. 会用 `?` + bind 防注入。
3. `query_as` + `FromRow` 映射流程。
4. 事务解决"批量操作原子性"。

验证数据：装了 SQLite CLI 的机器可以 `sqlite3 books.db` 进去 `SELECT * FROM books;`；没装就用本章样例里的 `query_as` 自己打一遍。

---

## 🧪 可运行样例（temple/ch27）

工作区根 `temple` 执行，每个样例都是可直接跑的真实程序，内部自带断言：

| 样例文件 | 覆盖内容 | 运行命令 |
|---------|---------|---------|
| `sqlx_pool_init.rs` | 连接池 + 建表迁移（幂等） | `cargo run -p ch27 --bin sqlx_pool_init` |
| `sqlx_crud.rs` | 完整 CRUD + `query_as`/`FromRow` 行映射 | `cargo run -p ch27 --bin sqlx_crud` |
| `sqlx_query.rs` | `fetch_optional` 可选结果 + `WHERE id = ?` 参数化查询 | `cargo run -p ch27 --bin sqlx_query` |
| `sqlx_transaction.rs` | 批量写事务原子性（失败整体回滚） | `cargo run -p ch27 --bin sqlx_transaction` |
| `sqlx_books_api.rs` | 实战全流程：Axum + State\<SqlitePool\> 落库 CRUD | `cargo run -p ch27 --bin sqlx_books_api` |

> 💡 样例默认连内存数据库 `sqlite::memory:`，避免污染工作区；想验证持久化，把连接串改成 `sqlite://books.db?mode=rwc` 即可，重启进程数据仍在。

### 反例：字符串拼接 SQL（务必避免）

```rust
// ❌ 反例：用户输入直接拼进 SQL —— 注入漏洞
let input = "1 OR 1=1";
sqlx::query(&format!("DELETE FROM books WHERE id = {}", input))
    .execute(&pool).await?;   // 危险！会把整个表删光

// ✅ 正确：? 占位符 + bind，值永不参与语法解析
sqlx::query("DELETE FROM books WHERE id = ?")
    .bind(1)
    .execute(&pool).await?;
```

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忽略池共享 | 每次新建连接慢 | 用 SqlitePool 作为 State |
| 拼 SQL | 注入风险 | ? 占位符+bind，值不参与语法解析 |
| 忘记 `?` 就 bind | `bind count` 报错 | `?` 数量与 `.bind()` 次数必须一一对应 |
| `bool` 直接绑定 | 类型不匹配 | 显式 `done as i64`，SQLite 布尔走 0/1 |
| 映射列类型不符 | decode error | 核对 i64/bool-as-int, 有多少列写多少字段 |
| 多用户同时写 | 锁冲突 | 事务/冷静重试 |
| 忘 init 建表 | 查询失败 | main 启动执行迁移 |
| 用 `:memory:` 想跨连接共享 | 第二个连接查不到 | 内存库每连接独立；用文件库或单一连接 |
| 事务中途提前 `?` 收手 | 部分写生效 | 错误时使事务 `rollback` 再返回 |

---

## 本章小结

- sqlx 原生 SQL + 异步 + 连接池 = Rust 数据库首选项。
- 建表/CRUD/映射结构体:query_as + FromRow。
- Axum 集成：`State<SqlitePool>` 全链路异步。
- 事务保原子,`?`+bind 保安全。

**进阶阅读**
- sqlx 官方书《SQLx》
- SQLite 官方文档关于 WAL 等

---

## 📁 本章可运行样例索引（temple/ch27）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch27 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `sqlx_pool_init.rs` | 连接池与建表迁移（第 27.2~27.3 节） | `cargo run -p ch27 --bin sqlx_pool_init` |
| `sqlx_crud.rs` | CRUD —— 插入 / 查询 / 更新 / 删除（第 27.4~27.5 节） | `cargo run -p ch27 --bin sqlx_crud` |
| `sqlx_query.rs` | 单条查询 + 可选结果（第 27.4.2 节） | `cargo run -p ch27 --bin sqlx_query` |
| `sqlx_transaction.rs` | 事务处理 —— 批量操作原子性（第 27.7 节） | `cargo run -p ch27 --bin sqlx_transaction` |
| `sqlx_books_api.rs` | 实战 —— SQLite 持久化图书 API（第 27.6 节 + 本章实战） | `cargo run -p ch27 --bin sqlx_books_api` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`ask()`, `batch_insert()`, `list()`, `update()`
- 结构体：`Book`, `BookInput`, `Item`
- 枚举：—
- trait：—


## ✅ 本章自测

1. 连接池解决什么问题?（→27.2）
2. `query_as` 是干嘛的?（→27.4）
3. bind 参数防注入原理?（→27.5）
4. 事务与锁的关系?（→27.7）