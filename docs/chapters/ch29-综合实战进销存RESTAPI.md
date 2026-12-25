// ⚠️ 依赖上文：State / Json / DbPool / RegisterReq 来自本章前几节，完整可跑版本见 temple/ch29
# 第 29 章 · 综合实战：完整 REST API（进销存风格）

> **本章目标**：把第 26~28 章的能力焊成一个真实项目——带 JWT 认证、SQLite 持久化、分层组织的"库存管理系统" API。它和学习者经历高度相关（做过进销存工具），是"我可以了"的最佳证明。
> 学完你将能：独立规划并完成一个多模块后端服务：认证/商品/库存/订单 + 中间件 + 数据库。

---

## 29.1 项目规划（先想清楚再写）

**业务模型：**
```
Product  { id, name, sku, price, stock }
Sale     { id, product_id, qty, price_at_sale, created_at }
```

**功能（按优先级排）**
1. 注册 / 登录（JWT）
2. 商品 CRUD（受保护）
3. 出库（扣库存 + 记账）
4. 库存低于阈值预警
5. 全部走 SQLite 持久化

**目录结构：**
```text
inventory_api/
├── Cargo.toml
└── src/
    ├── main.rs          # 启动、路由组装
    ├── db.rs            # 连接池、建表、事务
    ├── models.rs        # 结构体(FromRow + Serialize)
    ├── auth.rs          # JWT 签发/验证 + AuthUser 提取器
    ├── handlers/
    │   ├── mod.rs
    │   ├── auth.rs      # register/login
    │   ├── products.rs  # product CRUD
    │   └── sales.rs     # sale related
```
> 参考第 17 章模块系统组织法——**main 薄、逻辑在库/模块**。

---

## 29.2 依赖一揽子

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }
bcrypt = "0.19"
anyhow = "1"
tower = { version = "0.5", features = ["util"] }
tower-http = { version = "0.6", features = ["cors", "trace"] }
tracing = "0.1"
tracing-subscriber = "0.3"
```

---

## 29.3 数据层（db.rs）

```rust
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use anyhow::Result;

pub async fn connect(database_url: &str) -> Result<SqlitePool> {
    Ok(SqlitePoolOptions::new()
        .max_connections(5)
        .min_connections(1)
        .connect(database_url).await?)
}

pub async fn init(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            username   TEXT UNIQUE NOT NULL,
            pass_hash  TEXT NOT NULL
        )"
    ).execute(pool).await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS products (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            name   TEXT NOT NULL,
            sku    TEXT UNIQUE NOT NULL,
            price  REAL NOT NULL,
            stock  INTEGER NOT NULL DEFAULT 0
        )"
    ).execute(pool).await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sales (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            product_id INTEGER NOT NULL,
            qty       INTEGER NOT NULL,
            price_at  REAL NOT NULL,
            created_at TEXT DEFAULT (datetime('now'))
        )"
    ).execute(pool).await?;
    Ok(())
}
```

---

## 29.4 模型层（models.rs）

```rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub price: f64,
    pub stock: i64,
}

#[derive(Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub sku: String,
    pub price: f64,
    pub stock: i64,
}

#[derive(Serialize, FromRow)]
pub struct Sale {
    pub id: i64,
    pub product_id: i64,
    pub qty: i64,
    pub price_at: f64,
    pub created_at: Option<String>,
}
```

> `FromRow` 让 `query_as` 直接把行塞进结构体——与第 27 章同款套路。

---

## 29.5 认证（auth.rs + JWT）

沿用第 28 章的 `issue_token`/`verify_token`/`AuthUser`，此处增加注册与登录 handler（挂到数据库）：

```rust
// ⚠️ 依赖上文定义的 `DbPool`、模型与 handler 导入，不能单独编译。
pub async fn register(
    State(pool): State<DbPool>,
    Json(body): Json<RegisterReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let pass_hash = bcrypt::hash(&body.password, 10).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("INSERT INTO users (username, pass_hash) VALUES (?, ?)")
        .bind(&body.username)
        .bind(&pass_hash)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;   // 用户名重复 → 409
    Ok(Json(serde_json::json!({ "message": "registered" })))
}

pub async fn login(
    State(pool): State<DbPool>,
    Json(body): Json<RegisterReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let row = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, username, pass_hash FROM users WHERE username = ?"
    )
    .bind(&body.username)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    if !bcrypt::verify(&body.password, &row.2).unwrap_or(false) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let token = issue_token(&body.username, 86400).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(serde_json::json!({ "token": token, "user": row.1 })))
}
```

---

## 29.6 商品与出库（含事务，核心价值！）

```rust
// ⚠️ 依赖上文定义的 `DbPool`、模型与 handler 导入，不能单独编译。
// 商品列表/新增/详情/删除 与第27章相同模式, 略。重点是出库:

pub async fn sell(
    State(pool): State<DbPool>,
    Json(body): Json<SellReq>,       // { product_id, qty }
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut tx = pool.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 1. 读当前售价（⚠️ SQLite 不支持 MySQL/PostgreSQL 的 `SELECT ... FOR UPDATE`！
    //    写事务一开，SQLite 就持整库写锁，读到的一致性由事务本身保证）
    let row = sqlx::query_as::<_, (f64,)>("SELECT price FROM products WHERE id = ?")
        .bind(body.product_id)
        .fetch_optional(&mut *tx).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // 2. 扣库存(条件更新保证非负)
    let result = sqlx::query(
        "UPDATE products SET stock = stock - ? WHERE id = ? AND stock >= ?"
    )
    .bind(body.qty)
    .bind(body.product_id)
    .bind(body.qty)
    .execute(&mut *tx).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return Err(StatusCode::CONFLICT);   // 库存不足
    }

    // 3. 记账
    sqlx::query("INSERT INTO sales (product_id, qty, price_at) VALUES (?, ?, ?)")
        .bind(body.product_id)
        .bind(body.qty)
        .bind(row.0)
        .execute(&mut *tx).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 4. 提交(原子! 要么库存+记账都成功, 要么都不变)
    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({ "ok": true, "sold_qty": body.qty })))
}
```

> 🚀 **这里的核心亮点**：`UPDATE ... WHERE stock >= ?` 的条件更新 + 事务 = **并发安全地扣库存**。即使同时 100 个人下单,也不会出现"卖空了还在卖"。这是第 24/27 章知识的实战价值落点。

---

## 29.7 低库存预警

```rust
// ⚠️ 依赖上文定义的 `DbPool`、模型与 handler 导入，不能单独编译。
pub async fn low_stock(
    State(pool): State<DbPool>,
) -> Result<Json<Vec<Product>>, StatusCode> {
    let items = sqlx::query_as::<_, Product>(
        "SELECT id, name, sku, price, stock FROM products WHERE stock < 10 ORDER BY stock ASC"
    )
    .fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(items))
}
```

---

## 29.8 main.rs 组装 + 路由保护

```rust
mod db;
mod models;
mod auth;
mod handlers;

use axum::{routing::{get, post}, Router, extract::State};
use sqlx::sqlite::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();
    let pool = db::connect("sqlite://inventory.db?mode=rwc").await?;
    db::init(&pool).await?;

    let state = AppState { pool };

    let app = Router::new()
        // 公开路由
        .route("/api/auth/register", post(handlers::auth::register))
        .route("/api/auth/login", post(handlers::auth::login))
        // 受保护路由(handler 内声明 AuthUser 提取器, 自动 401)
        .route("/api/products", get(handlers::products::list).post(handlers::products::create))
        .route("/api/products/{id}", get(handlers::products::get).delete(handlers::products::delete))
        .route("/api/sell", post(handlers::sales::sell))
        .route("/api/low-stock", get(handlers::low_stock))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    tracing::info!("API 启动: http://127.0.0.1:8080");
    axum::serve(listener, app).await?;
    Ok(())
}
```

**测试脚本（curl 全链路）：**

```bash
# 0. 下面用 bash 语法（$TOKEN / $()）；Windows PowerShell 请改用 (Invoke-RestMethod ...).token
# 1. 注册
curl -X POST localhost:8080/api/auth/register -H "Content-Type: application/json" -d '{"username":"boss","password":"123456"}'
# 2. 登录拿 token
TOKEN=$(curl -s -X POST localhost:8080/api/auth/login -H "Content-Type: application/json" -d '{"username":"boss","password":"123456"}' | jq -r .token)
# 3. 建商品
curl -X POST localhost:8080/api/products -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{"name":"螺丝","sku":"SC01","price":0.5,"stock":100}'
# 4. 出库
curl -X POST localhost:8080/api/sell -H "Content-Type: application/json" -H "Authorization: Bearer $TOKEN" -d '{"product_id":1,"qty":5}'
# 5. 预警
curl -s localhost:8080/api/low-stock -H "Authorization: Bearer $TOKEN"
# 6. 未带 token 访问 /api/products → 401
```

---

## 🎯 本章验收标准（逐条打勾）

1. [ ] 注册/登录成功,JWT 能保护除 /auth 外的接口。
2. [ ] 商品增删查全部落地 SQLite,重启后数据不丢。
3. [ ] 出库扣减库存且写入 sales;超售返回 409。
4. [ ] 低库存接口按阈值过滤排序。
5. [ ] `DELETE /api/products/1` 必须处理"有销售记录的关联"（外键约束或级联）。
6. [ ] 能说清每个 handler 里的 `State` 从哪来、`AuthUser` 何时校验。

**扩展方向（任选）**
- 采购入库 `/api/purchase`(加库存 + 记账)。
- 报表:`/api/sales/summary` 按日聚合。
- 分页:`?page=&size=`。
- 单元测试（把 sell 逻辑抽成 lib 函数 + 内存 SQLite 测试）。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 超卖 | 库存变负 | 条件 UPDATE `stock >= ?` + 事务 |
| 扣库存与记账不在同一事务 | 数据不一致（货少了一条记录都没写） | 两条 SQL 放进同一 `tx`，用 `&mut *tx` 执行 |
| 删除被引用的商品 | 外键/孤儿 | 设计级联或先检查 sales |
| token 过期但缓存 | 偶发 401 | 前端重新登录 |
| SQLite 并发写 | `database is locked` | 开 WAL（`PRAGMA journal_mode=WAL;`）+ 缩短事务 + 失败重试 |

---

## 本章小结

- 完整后端 = 认证(JWT) + 持久化(SQLite + sqlx) + 业务(事务保一致性) + 分层(main/handlers/models/db)。
- 条件 UPDATE + 事务 = 无锁防超卖; 这是库存系统区别于 demo 的关键。
- 路由公开/受保护分置；curl 全链路测试闭环。

**进阶阅读**
- OpenAPI 文档自动生成：`utoipa` + `utoipa-axum`；客户端 SDK 生成
- 云原生：Docker 化 + CI

---

## 📁 本章可运行样例索引（temple/ch29）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch29 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `db_init.rs` | 数据层 —— 连接池 + 建表迁移（第 29.3 节） | `cargo run -p ch29 --bin db_init` |
| `auth_flow.rs`（bin 名 `auth_flow_demo`） | 认证层 —— 注册 / 登录 / 受保护路由（第 29.5 节） | `cargo run -p ch29 --bin auth_flow_demo` |
| `product_crud.rs` | 商品 CRUD —— 受保护路由 + SQLite 落库（第 29.6 节） | `cargo run -p ch29 --bin product_crud` |
| `sell_transaction.rs` | 出库 —— 事务 + 条件更新防超卖（第 29.6 节核心） | `cargo run -p ch29 --bin sell_transaction` |
| `inventory_api.rs` | 综合实战 —— 完整进销存 API 全链路验证（第 29 章目标） | `cargo run -p ch29 --bin inventory_api` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`send()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. 为什么出库必须用事务？（→29.6）
2. `WHERE stock >= ?` 在防超卖中起什么作用？（→29.6）
3. 受保护路由如何声明？（→29.8 + 28章）
4. 若删除的商品已有 sales 记录, 数据库层出什么问题？（→验收5）