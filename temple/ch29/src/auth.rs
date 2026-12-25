//! 认证层：JWT 签发/验证 + login/register handler + AuthUser 提取器（第 29.5 节）

use crate::models::RegisterReq;
use axum::{
    extract::{FromRequestParts, State},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Json},
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::sqlite::SqlitePool;
use std::time::{SystemTime, UNIX_EPOCH};

/// 全局共享状态：连接池（由 main 组装注入）
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

const SECRET: &[u8] = b"change-me-in-prod";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

fn now_ts() -> usize {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
}

pub fn issue_token(username: &str, ttl_secs: usize) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: username.to_string(),
        exp: now_ts() + ttl_secs,
        iat: now_ts(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(SECRET).expect("HS256 密钥非空"))
}

pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    // leeway = 0：严格拒绝已过期 token（库默认给 60s 宽松期）
    let val = Validation {
        leeway: 0,
        ..Validation::default()
    };
    let data = decode::<Claims>(token, &DecodingKey::from_secret(SECRET).expect("HS256 密钥非空"), &val)?;
    Ok(data.claims)
}

/// 注册：bcrypt 哈希后落库；用户名重复 → 409
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let pass_hash =
        bcrypt::hash(&body.password, 10).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("INSERT INTO users (username, pass_hash) VALUES (?, ?)")
        .bind(&body.username)
        .bind(&pass_hash)
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::CONFLICT)?;
    Ok(Json(json!({ "message": "registered" })))
}

/// 登录：比对 bcrypt 哈希，通过则签发 token
pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<RegisterReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let row = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, username, pass_hash FROM users WHERE username = ?",
    )
    .bind(&body.username)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    if !bcrypt::verify(&body.password, &row.2).unwrap_or(false) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let token =
        issue_token(&body.username, 86400).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "token": token, "user": row.1 })))
}

/// AuthUser 提取器：从 Authorization: Bearer 头验签后把用户塞进 handler（自动 401）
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

/// 供需要快速组装的 bin 直接使用（简化 IntoResponse 样板）
pub fn json_ok(v: serde_json::Value) -> impl IntoResponse {
    (StatusCode::OK, Json(v))
}