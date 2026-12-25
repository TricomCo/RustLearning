//! 文件模块（wc.rs 的 bin 适配）：词频统计逻辑
//! 使用：配合 wordcount_modules.rs 中 #[path = "helper/wc_split.rs"] mod wc;

use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut freq = HashMap::new();
    for w in text.split_whitespace() {
        *freq.entry(w).or_insert(0) += 1;
    }
    freq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let f = count_words("x y x");
        assert_eq!(f.get("x"), Some(&2));
        assert_eq!(f.get("y"), Some(&1));
    }
}