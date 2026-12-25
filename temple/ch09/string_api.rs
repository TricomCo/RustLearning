//! 样例：实用字符串 API 巡礼（第 9.5 节）
//! 运行：cargo run -p ch09 --bin string_api

fn main() {
    let text = String::from("  Hello, Rust World  ");

    // 清理
    assert_eq!(text.trim(), "Hello, Rust World");
    assert_eq!(text.to_lowercase(), "  hello, rust world  ");
    assert_eq!(text.to_uppercase(), "  HELLO, RUST WORLD  ");

    // 查找
    assert!(text.contains("Rust"));
    assert!(text.starts_with("  He"));
    assert_eq!(text.find("Rust"), Some(9));

    // 拆分
    let parts: Vec<&str> = text.trim().split(',').collect();
    assert_eq!(parts, vec!["Hello", " Rust World"]);
    let lol: Vec<&str> = "a::b::c".split("::").collect();
    assert_eq!(lol, vec!["a", "b", "c"]);

    // 替换
    let rep = text.replace("Rust", "RustLang");
    assert_eq!(rep, "  Hello, RustLang World  ");

    // 判断
    assert!(!text.is_empty());

    // 子串
    assert_eq!(&text[2..7], "Hello");

    // 转换
    let num: i32 = "42".parse().unwrap();
    assert_eq!(num, 42);

    // 更多实用操作
    assert_eq!("hello".repeat(2), "hellohello");
    assert_eq!("a b c".split_whitespace().count(), 3);

    println!("string_api 样例运行通过");
}