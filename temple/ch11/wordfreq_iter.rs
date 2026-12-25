//! 样例：实战 —— 迭代器重写词频统计（与第 10 章对比，第 11 章实战任务）
//! 运行：cargo run -p ch11 --bin wordfreq_iter

use std::collections::HashMap;

fn word_freq(text: &str) -> HashMap<&str, u32> {
    let stop: Vec<&str> = vec!["the", "a", "an"];
    let mut freq = HashMap::new();
    for w in text
        .split_whitespace()
        .filter(|w| !stop.contains(w))
    {
        *freq.entry(w).or_insert(0) += 1;
    }
    freq
}

fn top3(text: &str) -> Vec<(&str, u32)> {
    let mut list: Vec<_> = word_freq(text).into_iter().collect();
    // 注意 list 元素是 (&str, u32)，写成元组索引方式避免 move out of reference
    list.sort_unstable_by_key(|(_, cnt)| std::cmp::Reverse(*cnt));
    list.into_iter().take(3).collect()
}

fn main() {
    let text = "the fox a the dog the quick fox an apple fox";
    let freq = word_freq(text);
    assert_eq!(freq.get("fox"), Some(&3));
    assert_eq!(freq.get("the"), None); // the 是停用词没进 freq
    assert_eq!(freq.get("quick"), Some(&1));

    let top = top3(text);
    assert_eq!(top[0], ("fox", 3));
    assert_eq!(top.len(), 3);

    println!("wordfreq_iter 样例运行通过");
}