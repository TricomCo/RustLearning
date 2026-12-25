# 第 28 章 · JWT 认证与 Axum 中间件

> **本章目标**：掌握 Web 应用最常用的无状态认证方案——JWT（JSON Web Token），并在 Axum 中用中间件实现鉴权流程。
> 学完你将能：签发/验签 JWT；用中间件保护路由；写登录接口；理解 Bearer Token 的完整链路。

---

## 28.1 JWT 是什么

### 28.1.1 一句话

JWT 是**服务端签发的、自包含的、可离线验证的**凭证：它把"用户身份 + 过期时间"编码进一段 token，服务端只需验签（不需要查库）即可确认身份。

对照表：

| 方案 | 服务端状态 | 特点 |
|------|-----------|------|
| Session + Cookie | 有（存服务端） | 需存储、易横向扩展时麻烦 |
| Token / JWT | **无（无状态）** | 无需存储、验签即用、可跨域 |
| Basic Auth | 无 | 每次都传密码,不安全 |

### 28.1.2 JWT 三段结构

```
header.payload.signature
eyJhbGciOiJIUzI1NiJ9.payload.sign
 └─────── header(算法) ───────┘  └─ payload(claims: sub/exp) ─┘  └─ 签名 ┘
```

- **Header**：算法（HS256 等）+ 类型。
- **Payload**：声明（claims）——`sub`（用户标识）、`exp`（过期时间）、`iat`（签发时间）、自定义字段。
- **Signature**：`HMAC-SHA256(header.payload, 密钥)`——服务端用密钥验签,伪造即否决。

---

## 28.2 依赖安装

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
jsonwebtoken = { version = "12", features = ["rust_crypto"] }   # JWT 库（必须选加密后端）
bcrypt = "0.19"               # 密码哈希（登录接口用）
tower = { version = "0.5", features = ["util"] }   # 中间件（示例样例中用到）
```

> 📌 **jsonwebtoken 12 的两个破坏性变更**：
> 1. `EncodingKey::from_secret` / `DecodingKey::from_secret` 现在返回 `Result`（内部会校验密钥非空），必须 `.expect(...)` 或 `?`；照 9.x 写 `&EncodingKey::from_secret(SECRET)` 会报 `expected &EncodingKey, found &Result<EncodingKey, Error>`。
> 2. **必须显式选加密后端**：12 把算法实现外包了，`features = ["rust_crypto"]`（纯 Rust，跨平台无系统依赖）或 `["aws_lc_rs"]`（C 后端，快但要装 aws-lc）。**不选的话编译能过、一运行就 panic**：`Could not automatically determine the process-level CryptoProvider from jsonwebtoken crate features`。这也是"编译绿 ≠ 能跑"的活教材。

---

## 28.3 签发与验证模块（纯函数,可测试）

```rust
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const SECRET: &[u8] = b"change-me-in-prod";       // 生产要换成环境变量

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,          // 用户名/用户 ID
    exp: usize,           // 过期(UTC 秒)
    iat: usize,           // 签发时间
}

fn now_ts() -> usize {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize
}

pub fn issue_token(username: &str, ttl_secs: usize) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: username.to_string(),
        exp: now_ts() + ttl_secs,          // 通常 24h = 86400
        iat: now_ts(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(SECRET).expect("HS256 密钥非空"))
}

pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(SECRET).expect("HS256 密钥非空"),
        &Validation::default(),            // 默认校验 exp 等
    )?;
    Ok(data.claims)
}
```

> 💡 **验签=信任**：任何 token 只要签名匹配就通过；不匹配/过期 → Err → 401。服务端无需记住"谁登录过"。

---

## 28.4 Axum 中间件：提取器大显身手

Axum 中做鉴权的惯用手段是 `FromRequestParts` 提取器——**在 handler 里直接声明**,失败自动返回 401:

```rust
// ⚠️ 依赖上文定义的 `verify_token` / `AuthUser` / handler，不能单独编译。
use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};

// 自定义提取器：从 Authorization 头拿 Bearer token, 验证后把用户塞进请求
pub struct AuthUser(pub String);

// axum 0.8 起 FromRequestParts 用原生 async fn in trait（Rust 1.75+）：
// 不再需要 #[async_trait] 和 axum::async_trait 了，直接 async fn
impl FromRequestParts<()> for AuthUser {          // 有共享状态时写 impl FromRequestParts<AppState>
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &()) -> Result<Self, Self::Rejection> {
        // 1. 取出 Authorization 头
        let header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        // 2. 解析 "Bearer <token>"
        let token = header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        // 3. 验签
        let claims = verify_token(token).map_err(|_| StatusCode::UNAUTHORIZED)?;

        Ok(AuthUser(claims.sub))
    }
}
```

用法：

```rust
use axum::{routing::get, Json, Router};

// ⚠️ 依赖上文：AuthUser 提取器定义见 28.3
async fn me(AuthUser(user): AuthUser) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "user": user }))
}

async fn public() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "note": "无需登录" }))
}

fn app() -> Router {
    Router::new()
        .route("/me", get(me))                 // 受保护：handler 声明 AuthUser 即要求鉴权
        .route("/public", get(public))         // 公开
}
```

> ✅ 样例 `jwt_extractor.rs` 里这个 handler 叫 protected_endpoint 这个名字（同样的签名 `async fn protected_endpoint(AuthUser(user): AuthUser) -> Json<...>`，只是改名以体现"受保护端点"），路由挂在 `/me` 上。
>
> ✅ 对比中间件 `middleware::from_fn`（请求前/后拦截）与提取器方案（handler 内显式声明）——两者都能做鉴权；提取器更"声明式"、类型安全、自动清理 401。复杂横切关注点（日志/限流/CORS) 用真·中间件更合适。

---

## 28.5 登录接口 + 密码哈希

```rust
// ⚠️ 依赖上文定义的 `verify_token` / `AuthUser` / handler，不能单独编译。
use bcrypt::{hash, verify};
use axum::extract::State;

// 用户表(内存版示意; 生产用第27章数据库)
#[derive(Clone)]
struct UserRow { username: String, pass_hash: String }

async fn login(
    State(users): State<Vec<UserRow>>,
    Json(body): Json<LoginReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user = users.iter().find(|u| u.username == body.username)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !verify(&body.password, &user.pass_hash).unwrap_or(false) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = issue_token(&user.username, 86400)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({ "token": token })))
}

#[derive(serde::Deserialize)]
struct LoginReq { username: String, password: String }

// 注册时哈希:
fn hash_pass(plain: &str) -> String {
    hash(plain, 10).expect("bcrypt 哈希失败")
}
```

完整链路：

```text
客户端 POST /login {username,password}
   → 服务端验密码(bcrypt verify)
   → 签发 JWT
   → 客户端保存 token 于 localStorage
后续请求:  Authorization: Bearer <token>
   → AuthUser 提取器验签 → handler 拿身份干活
```

---

## 28.6 真·中间件另一用法：统一日志

```rust
// ⚠️ 依赖上文定义的 `verify_token` / `AuthUser` / handler，不能单独编译。
use axum::middleware::{self, Next};
use axum::http::Request;

async fn logger(
    req: Request<axum::body::Body>,
    next: Next,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    println!(">> {method} {path}");

    let res = next.run(req).await;         // 放行

    println!("<< {} {}", res.status(), path);
    Ok(res)
}

fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .layer(middleware::from_fn(logger))   // 全局包裹
}
```

> `next.run(req)` 是放行点；before/after 可以分别写前处理与后处理(日志/耗时统计)。

---

## 🎯 本章实战 + 验收标准

**任务：完整认证 API**

```rust
// 1. POST /register {username, password} → 存内存或 SQLite, 返回 201
// 2. POST /login    {username, password} → 返回 { token }
// 3. GET  /me       (带 Bearer) → 返回当前用户 或 401
// 4. GET  /public   无需登录
```

**验收标准**
1. `curl` 登录拿 token、带 token 访问 /me、不带 token 时得到 401。
2. 篡改 token（改一个字符）再访问 → 401（验签失败）。
3. 说清"Payload 可读但不可改"的含义（base64url 解码即可读，改了签名就对不上）。
4. 用 JWT 调试工具（jwt.io）看 payload 内容。

```bash
# 注意：`jq` 与 `$()` 是 bash 语法；Windows PowerShell 里用 (Invoke-RestMethod ...).token
TOKEN=$(curl -s -X POST localhost:3000/login -H "Content-Type: application/json" -d '{"username":"alice","password":"pw"}' | jq -r .token)
curl -s localhost:3000/me -H "Authorization: Bearer $TOKEN"
```

---

## 🧪 可运行样例（temple/ch28）

工作区根 `temple` 执行，每个样例都是可直接跑的真实程序，内部自带断言：

| 样例文件 | 覆盖内容 | 运行命令 |
|---------|---------|---------|
| `jwt_issue_verify.rs` | 签发 / 验签 / 篡改 / 过期 四场景 | `cargo run -p ch28 --bin jwt_issue_verify` |
| `jwt_extractor.rs` | AuthUser 提取器鉴权 + 401 语义 | `cargo run -p ch28 --bin jwt_extractor` |
| `login_bcrypt.rs` | bcrypt 哈希存库 + 登录比对 | `cargo run -p ch28 --bin login_bcrypt` |
| `auth_middleware.rs` | `middleware::from_fn` 统一日志 | `cargo run -p ch28 --bin auth_middleware` |
| `auth_flow.rs` | 实战全流程：register/login/me/public | `cargo run -p ch28 --bin auth_flow` |

> 💡 全部样例采用 `tower::ServiceExt::oneshot` 内存请求，无需真实端口即可自动化验证完整认证链路（含 401 分支）。

### 反例：验签宽松期（leeway）陷阱

```rust
// ❌ 反例：默认 Validation 有 60s 宽松期,刚签发的 token 即使 exp 已过也能通过
let ttl_1s = issue_token("bob", 1);
std::thread::sleep(Duration::from_secs(2)); // 明明过期了……
assert!(verify_token(&ttl_1s).is_ok());     // 但默认 leeway 仍放行!

// ✅ 正确：生产按需收紧宽松期（时钟偏差才需要它）
let mut val = Validation::default();
val.leeway = 0;   // 严格拒绝已过期 token
let data = decode::<Claims>(token, &DecodingKey::from_secret(SECRET).expect("HS256 密钥非空"), &val)?;
```

### 反例：明文存密码 / 用户输入拼登录取值

```rust
// ❌ 反例一：明文存库,拖库即泄漏
users.insert(name, password.clone());

// ✅ 正确：bcrypt 加盐哈希,库里只有 `$2b$10$...`
users.insert(name, bcrypt::hash(&password, 10)?);

// ❌ 反例二：AuthUser 提取器里手撕字符串出错时含糊
let token = &header[7..];              // header 没有 "Bearer " 会 panic

// ✅ 正确：strip_prefix 版式,拿不到直接 401
let token = header.strip_prefix("Bearer ").ok_or(StatusCode::UNAUTHORIZED)?;
```

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 密钥硬编码 | 泄漏 | 环境变量/配置文件 |
| 忘记过期校验 | token 永有效 | Validation 默认查 exp,也可自定义 |
| 默认 leeway 宽松 | 已过期 token 仍放行 | 按需 `val.leeway = 0` 收紧 |
| Bearer 前缀写错 | 401 | strip_prefix 稳健 |
| 密文用 bcrypt 而非明文 | 泄漏风险 | 永远哈希用户密码 |
| 把 JWT 放 URL | 日志泄漏 | 用 Authorization 头 |
| TTL=0 想立即过期 | 仍验签通过 | exp 必须早于当前时刻,别撞 leeway |

---

## 本章小结

- JWT 三段式结构、无状态、验签即可用。
- `jsonwebtoken` 签发/验签；`bcrypt` 哈希密码。
- Axum `FromRequestParts` 提取器 = 类型安全鉴权。
- 认证链路：login 签发 → 客户端存 token → 请求带 Bearer → 提取器验签。

**进阶阅读**
- jwt.io 官网 Debugger
- Axum 官方 `auth` example

---

## 📁 本章可运行样例索引（temple/ch28）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch28 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `jwt_issue_verify.rs` | JWT 签发 / 验证 / 过期（第 28.3 节） | `cargo run -p ch28 --bin jwt_issue_verify` |
| `jwt_extractor.rs` | AuthUser 提取器 —— 类型安全鉴权（第 28.4 节） | `cargo run -p ch28 --bin jwt_extractor` |
| `login_bcrypt.rs` | 登录接口 + bcrypt 密码哈希（第 28.5 节） | `cargo run -p ch28 --bin login_bcrypt` |
| `auth_middleware.rs` | 真·中间件 —— 统一日志 before/after（第 28.6 节） | `cargo run -p ch28 --bin auth_middleware` |
| `auth_flow.rs` | 实战 —— 完整认证 API（register / login / me / public） | `cargo run -p ch28 --bin auth_flow` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`ask_uri()`, `check_login()`, `index()`, `public_endpoint()`, `public_ep()`, `send()`
- 结构体：`Credential`
- 枚举：—
- trait：—


## ✅ 本章自测

1. JWT 为什么"无状态"?（→28.1）
2. 篡改 payload 会发生什么?（→28.3）
3. 提取器方案 vs 中间件方案的取舍?（→28.4/28.6）
4. 为什么不能明文存密码?（→28.5）