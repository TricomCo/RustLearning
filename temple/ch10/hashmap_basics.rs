//! 样例：HashMap 键值映射 —— 创建、读取、所有权、entry API（第 10.2 节）
//! 运行：cargo run -p ch10 --bin hashmap_basics

use std::collections::HashMap;

fn main() {
    // 创建与插入
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    assert_eq!(scores.len(), 2);

    // 读取
    match scores.get("Blue") {
        Some(&score) => assert_eq!(score, 10),
        None => unreachable!(),
    }
    assert_eq!(scores.get("Red"), None);

    // 插入所有权语义：key/value 被 move 进 map
    let key = String::from("Red");
    let value = 42;
    scores.insert(key, value);
    // println!("{{key}}"); // ❌ 已在上一行被 move
    assert_eq!(scores.get("Red"), Some(&42));

    // entry API：不存在则插入默认值，存在则原地 +1
    let mut freq = HashMap::new();
    *freq.entry("a".to_string()).or_insert(0) += 1;
    *freq.entry("a".to_string()).or_insert(0) += 1;
    *freq.entry("b".to_string()).or_insert(0) = freq.get("b").copied().unwrap_or(0) + 1;
    assert_eq!(freq.get("a"), Some(&2));
    assert_eq!(freq.get("b"), Some(&1));

    // 词频统计一行版（借用 &str 键，无需 to_string）
    let mut wc: HashMap<&str, u32> = HashMap::new();
    for word in "a b a c a".split_whitespace() {
        *wc.entry(word).or_insert(0) += 1;
    }
    assert_eq!(wc.get("a"), Some(&3));
    assert_eq!(wc.get("c"), Some(&1));

    println!("hashmap_basics 样例运行通过");
}