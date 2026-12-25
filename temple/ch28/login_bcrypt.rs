//! 样例：登录接口 + bcrypt 密码哈希（第 28.5 节）
//! 运行：cargo run -p ch28 --bin login_bcrypt
//! 说明：注册时只存哈希；登录用 bcrypt::verify 比对（恒定时间，防暴力/彩虹表）。

use bcrypt::{hash, verify};

/// 注册：明文密码 → 加盐哈希（永远不要把明文落库！）
fn hash_pass(plain: &str) -> String {
    hash(plain, 10).expect("bcrypt 哈希失败") // cost=10，越大越慢越安全
}

/// 校验一张用户表里保存的哈希
fn check_login(users: &[(&str, &str)], username: &str, password: &str) -> bool {
    match users.iter().find(|(u, _)| *u == username) {
        Some((_, stored_hash)) => verify(password, stored_hash).unwrap_or(false),
        None => false,
    }
}

fn main() {
    // 注册流程：只存哈希
    let stored_alice = hash_pass("correct-horse");
    let stored_bob = hash_pass("battery-staple");

    // 哈希值永远不会等于明文
    assert_ne!(stored_alice, "correct-horse");
    // 相同密码两次哈希结果不同（盐随机）——也是合理行为
    assert_ne!(hash_pass("same"), hash_pass("same"), "bcrypt 每次加盐不同");

    // 模拟内存用户表（生产用数据库）
    let users: Vec<(&str, &str)> = vec![("alice", &stored_alice), ("bob", &stored_bob)];

    // 登录成功
    assert!(check_login(&users, "alice", "correct-horse"));
    // 密码错 -> 失败
    assert!(!check_login(&users, "alice", "wrong-password"));
    // 用户不存在 -> 失败
    assert!(!check_login(&users, "mallory", "correct-horse"));

    // 空密码也能拒绝
    assert!(!check_login(&users, "alice", ""));

    println!("login_bcrypt 样例运行通过（哈希存库 + 登录比对 + 防绕过全部正确）");
}