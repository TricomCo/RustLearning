//! 样例：实战 —— 完整认证 API（register / login / me / public）
//! 运行：cargo run -p ch28 --bin auth_flow
//! 说明：内存用户表（生产用第 27 章数据库）+ bcrypt 存哈希 + JWT 签发 +
//!       AuthUser 提取器鉴权；oneshot 内存请求模拟 curl 全流程。

use axum::{
    extract::{FromRequestParts, State},
    http::{request::Parts, Request, StatusCode},
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use bcrypt::{hash, verify};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

const SECRET: &[u8] = b"change-me-in-prod";

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

fn now_ts() -> usize {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
}

fn issue_token(username: &str, ttl_secs: usize) -> Result<String, jsonwebtoken::errors::Error> {
    encode(
        &Header::default(),
        &Claims {
            sub: username.to_string(),
            exp: now_ts() + ttl_secs,
            iat: now_ts(),
        },
        &EncodingKey::from_secret(SECRET).expect("HS256 密钥非空"),
    )
}

fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(SECRET).expect("HS256 密钥非空"),
        &Validation::default(),
    )?;
    Ok(data.claims)
}

// 内存用户表：username → 密码哈希
#[derive(Clone)]
struct AppState {
    users: std::sync::Arc<Mutex<HashMap<String, String>>>,
}

#[derive(Deserialize)]
struct Credential {
    username: String,
    password: String,
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<Credential>,
) -> impl IntoResponse {
    let mut users = state.users.lock().unwrap();
    if users.contains_key(&body.username) {
        return StatusCode::CONFLICT.into_response();
    }
    let stored = hash(&body.password, 10).expect("bcrypt 哈希失败");
    users.insert(body.username.clone(), stored);
    StatusCode::CREATED.into_response()
}

async fn login(
    State(state): State<AppState>,
    Json(body): Json<Credential>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let users = state.users.lock().unwrap();
    let stored = users.get(&body.username).ok_or(StatusCode::UNAUTHORIZED)?;
    if !verify(&body.password, stored).unwrap_or(false) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let token = issue_token(&body.username, 86400)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "token": token, "user": body.username })))
}

pub struct AuthUser(pub String);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let claims = verify_token(token).map_err(|_| StatusCode::UNAUTHORIZED)?;
        Ok(AuthUser(claims.sub))
    }
}

async fn me(AuthUser(user): AuthUser) -> Json<serde_json::Value> {
    Json(json!({ "user": user }))
}

async fn public_ep() -> Json<serde_json::Value> {
    Json(json!({ "note": "public endpoint" }))
}

#[tokio::main]
async fn main() {
    let state = AppState {
        users: std::sync::Arc::new(Mutex::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/public", get(public_ep))
        .with_state(state);

    async fn send(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<&str>,
        token: Option<&str>,
    ) -> (StatusCode, String) {
        let mut builder = Request::builder().method(method).uri(uri);
        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        if let Some(t) = token {
            builder = builder.header("Authorization", format!("Bearer {t}"));
        }
        let req = builder
            .body(axum::body::Body::from(body.unwrap_or("").to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    // 1) register
    let (s, _) = send(
        &app,
        "POST",
        "/register",
        Some(r#"{"username":"alice","password":"hunter2"}"#),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    // 重复注册 → 409
    let (s, _) = send(
        &app,
        "POST",
        "/register",
        Some(r#"{"username":"alice","password":"hunter2"}"#),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // 2) login 正确 → 200 + token
    let (s, body) = send(
        &app,
        "POST",
        "/login",
        Some(r#"{"username":"alice","password":"hunter2"}"#),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token = serde_json::from_str::<serde_json::Value>(&body).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_string();

    // login 密码错误 → 401
    let (s, _) = send(
        &app,
        "POST",
        "/login",
        Some(r#"{"username":"alice","password":"wrong"}"#),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // 3) /me 带 token → 200
    let (s, body) = send(&app, "GET", "/me", None, Some(&token)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).unwrap()["user"],
        "alice"
    );

    // /me 无 token → 401；坏 token → 401
    let (s, _) = send(&app, "GET", "/me", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = send(&app, "GET", "/me", None, Some("tampered.token.value")).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // 4) /public 无需登录
    let (s, _) = send(&app, "GET", "/public", None, None).await;
    assert_eq!(s, StatusCode::OK);

    println!("auth_flow 样例运行通过（注册/登录/鉴权/401 全链路正确）");
}