//! ch18 库：单元测试与文档测试的演示载体
//! 文档测试挂在文档注释 `# 示例` 代码块上，由 `cargo test -p ch18 --doc` 自动验证。

/// 计算两数的差。
///
/// # 示例
/// ```
/// use ch18::subtract;
/// assert_eq!(subtract(10, 4), 6);
/// ```
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

/// 统计词频，返回 `HashMap<&str, u32>`。
///
/// # 示例
/// ```
/// use ch18::count_words;
/// let f = count_words("a a b");
/// assert_eq!(f["a"], 2);
/// assert_eq!(f.get("z"), None);
/// ```
/// 隐藏行技巧：以 `#` 开头的行照常编译但不在文档中显示。
/// ```
/// let x = 1;
/// # let hidden = 2;
/// let _ = x + hidden;
/// ```
pub fn count_words(text: &str) -> std::collections::HashMap<&str, u32> {
    let mut freq = std::collections::HashMap::new();
    for w in text.split_whitespace() {
        *freq.entry(w).or_insert(0) += 1;
    }
    freq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtract_works() {
        assert_eq!(subtract(10, 4), 6);
    }

    #[test]
    fn count_words_empty() {
        assert!(count_words("").is_empty());
    }
}