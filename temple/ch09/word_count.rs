//! 样例：实战 —— 文本统计小程序（第 9 章实战任务）
//! 运行：cargo run -p ch09 --bin word_count

use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_string()).or_insert(0) += 1;
    }
    map
}

fn main() {
    let text = "Rust 是 一门 令人 兴奋 的 语言 Rust 的 安全性 Rust 的 性能";
    let map = word_count(text);

    assert_eq!(map.get("Rust"), Some(&3));
    assert_eq!(map.get("的"), Some(&3));

    // 扩展1：按标点分隔计数
    let c = "苹果、香蕉、苹果".replace("、", "，");
    let segs: Vec<&str> = c.split('，').collect();
    assert_eq!(segs.len(), 3);

    // 扩展2：字符数 vs 字节数
    let cs = "你好Rust";
    assert_eq!(cs.chars().count(), 6);
    assert_eq!(cs.len(), 10); // 3+3+4

    // 扩展3：安全切片（不越字符边界）
    assert_eq!(&cs[0..3], "你");
    assert!(cs.is_char_boundary(3));

    println!("word_count 样例运行通过");
}