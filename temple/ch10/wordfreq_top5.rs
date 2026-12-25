//! 样例：实战 —— 词频统计 + 停用词过滤 + Top 5 输出（第 10.4 节）
//! 运行：cargo run -p ch10 --bin wordfreq_top5

use std::collections::{HashMap, HashSet};

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the fox is a fast fox";
    // 扩展任务1：停用词列表
    let stop_words: HashSet<&str> = ["the", "is", "a"].iter().copied().collect();

    let mut freq: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        if stop_words.contains(word) {
            continue;
        }
        *freq.entry(word).or_insert(0) += 1;
    }

    // 扩展任务2：按词频降序，输出 Top 5
    let mut items: Vec<_> = freq.into_iter().collect();
    items.sort_by_key(|&(_, c)| std::cmp::Reverse(c));

    let top: Vec<(&str, u32)> = items.iter().copied().take(5).collect();
    assert_eq!(top[0], ("fox", 3)); // 唯一多次出现的词必然第一
    assert_eq!(top[0].1, 3);
    assert_eq!(top.len(), 5);

    for (w, _) in &items {
        assert!(!stop_words.contains(w)); // 停用词不应出现
    }

    println!("wordfreq_top5 样例运行通过");
}