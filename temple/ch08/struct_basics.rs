//! 样例：结构体的定义、实例化与便捷初值语法（第 8.1 节）
//! 运行：cargo run -p ch08 --bin struct_basics

#[derive(Debug, Clone)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

fn build_user(email: String, username: String) -> User {
    User {
        email, // 字段名与变量同名 → 简写
        username,
        sign_in_count: 1,
        active: true,
    }
}

// 元组结构体：字段无名字
struct Color(i32, i32, i32);

// 单元结构体：无字段，常用于标记类型
struct Marker;

fn main() {
    let mut user1 = User {
        email: String::from("a@example.com"),
        username: String::from("alice"),
        sign_in_count: 1,
        active: true,
    };
    user1.email = String::from("b@example.com"); // 需要 user1 是 mut
    assert_eq!(user1.email, "b@example.com");
    assert_eq!(user1.username, "alice");

    let user_b = build_user(String::from("c@example.com"), String::from("bob"));
    assert_eq!(user_b.username, "bob");
    assert_eq!(user_b.sign_in_count, 1);

    // .. 更新语法：非 Copy 字段（username/email）被移动走
    // 先给 user1 clone 一份避免后续使用报错
    let user2 = User {
        email: String::from("new@example.com"),
        ..user1.clone()
    };
    assert_eq!(user1.username, "alice"); // clone 后原值仍可用
    assert_eq!(user2.email, "new@example.com");
    assert_eq!(user2.username, "alice"); // 从 user1 抄过来
    assert!(user2.active);

    // 元组结构体
    let black = Color(0, 0, 0);
    assert_eq!(black.0, 0);
    assert_eq!(black.1, 0);
    assert_eq!(black.2, 0);

    // 单元结构体
    let m = Marker;
    let _ = m;

    println!("struct_basics 样例运行通过");
}