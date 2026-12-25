//! 样例：AuthUser 提取器 —— 类型安全鉴权（第 28.4 节）
//! 运行：cargo run -p ch28 --bin jwt_extractor
//! 说明：自定义 FromRequestParts 提取器，从 Authorization: Bearer 头验签；
//!       受保护路由缺 token / 坏 token → 401；带合法 token → 返回用户。

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, Request, StatusCode},
    response::Json,
    routing::get,
    Router,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower::ServiceExt;

const SECRET: &[u8] = b"change-me-in-prod";

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
    iat: usize,
}

fn now_ts() -> usize {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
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

// 自定义提取器：验签成功后把手持用户名的值塞进 handler
pub struct AuthUser(pub String);

impl FromRequestParts<()> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &(),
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

async fn protected_endpoint(AuthUser(user): AuthUser) -> Json<serde_json::Value> {
    Json(json!({ "user": user, "note": "身份已验证" }))
}

async fn public_endpoint() -> Json<serde_json::Value> {
    Json(json!({ "note": "无需登录" }))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/me", get(protected_endpoint)) // 受保护
        .route("/public", get(public_endpoint)); // 公开

    // 1) 无 token → 401
    let (s, _) = ask_uri(&app, None, "/me").await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "无 token 必须 401");

    // 2) 坏 token → 401
    let (s, _) = ask_uri(&app, Some("not-a-jwt"), "/me").await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "坏 token 必须 401");

    // 3) 合法 token → 200 + 用户身份
    let token = issue_token("bob", 3600).unwrap();
    let (s, body) = ask_uri(&app, Some(&token), "/me").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["user"], "bob");

    // 4) 公开路由无需 token
    let req = Request::builder()
        .uri("/public")
        .body(axum::body::Body::from(""))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    println!("jwt_extractor 样例运行通过（401×2 + 合法 200 + 公开路由全部正确）");
}

async fn ask_uri(app: &Router, auth: Option<&str>, uri: &str) -> (StatusCode, String) {
    let mut builder = Request::builder().method("GET").uri(uri);
    if let Some(t) = auth {
        builder = builder.header("Authorization", format!("Bearer {t}"));
    }
    let req = builder.body(axum::body::Body::from("")).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}