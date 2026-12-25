//! 样例：JWT 签发 / 验证 / 过期（第 28.3 节）
//! 运行：cargo run -p ch28 --bin jwt_issue_verify
//! 说明：纯函数测试 —— 签发 → 验签成功、篡改 → 验签失败、过期 → 验签失败。

use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const SECRET: &[u8] = b"change-me-in-prod"; // 生产要换成环境变量

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Claims {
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

pub fn issue_token(username: &str, ttl_secs: usize) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        sub: username.to_string(),
        exp: now_ts() + ttl_secs,
        iat: now_ts(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(SECRET).expect("HS256 密钥非空"))
}

pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    // leeway=0：严格拒绝已过期 token（库默认有 60s 宽松期）
    let val = Validation {
        leeway: 0,
        ..Validation::default()
    };
    let data = decode::<Claims>(token, &DecodingKey::from_secret(SECRET).expect("HS256 密钥非空"), &val)?;
    Ok(data.claims)
}

fn main() {
    // 1) 正常签发 + 验证
    let token = issue_token("alice", 3600).expect("签发失败");
    let claims = verify_token(&token).expect("验签失败");
    assert_eq!(claims.sub, "alice");

    // token 是 base64 三段：payload 本身可读，但改动即失效
    assert_eq!(token.split('.').count(), 3, "JWT 必须是 header.payload.signature 三段");

    // 2) 篡改任意中间字符 → 验签失败
    let mut tampered: Vec<char> = token.chars().collect();
    let last = tampered.len() - 1;
    tampered[last] = if tampered[last] == 'a' { 'b' } else { 'a' };
    let tampered: String = tampered.into_iter().collect();
    assert!(verify_token(&tampered).is_err(), "篡改后的 token 必须验签失败");

    // 3) 用错误的密钥验签 → 失败（伪造服务器签发者不可行）
    let wrong = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(b"another-secret").expect("HS256 密钥非空"),
        &Validation::default(),
    );
    assert!(wrong.is_err(), "换密钥必须验签失败");

    // 4) 过期 token：直接构造 exp 已过去 60 秒的凭证 → 必须拒绝
    let expired_claims = Claims {
        sub: "bob".to_string(),
        exp: now_ts() - 60,
        iat: now_ts() - 3600,
    };
    let expired = encode(
        &Header::default(),
        &expired_claims,
        &EncodingKey::from_secret(SECRET).expect("HS256 密钥非空"),
    )
    .expect("签发失败");
    assert!(
        verify_token(&expired).is_err(),
        "过期 token 必须验签失败"
    );

    println!("jwt_issue_verify 样例运行通过（签发/验签/篡改/过期 四场景全部正确）");
}