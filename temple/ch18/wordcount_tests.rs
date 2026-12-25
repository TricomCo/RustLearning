//! 样例：实战 —— 为词频统计写测试（第 18.5 节）
//! 运行：cargo run -p ch18 --bin wordcount_tests
//! 单测：cargo test -p ch18 --bin wordcount_tests
//! 说明：count_words 位于 lib.rs，本样例用 `use ch18::...` 演示黑盒式调用。

use ch18::count_words;

fn main() {
    assert!(count_words("").is_empty());
    let f = count_words("a a b a");
    assert_eq!(f["a"], 3);
    assert_eq!(f["b"], 1);
    assert_eq!(count_words("  hello    world  ").len(), 2);
    println!("wordcount_tests 样例运行通过（完整单测请运行 cargo test -p ch18 --bin wordcount_tests）");
}

#[cfg(test)]
mod tests {
    use ch18::count_words;

    #[test]
    fn empty_string() {
        assert!(count_words("").is_empty());
    }

    #[test]
    fn repeated_words() {
        let freq = count_words("a a b a");
        assert_eq!(freq["a"], 3);
        assert_eq!(freq["b"], 1);
    }

    #[test]
    fn whitespace_separated() {
        let freq = count_words("  hello    world  ");
        assert_eq!(freq.len(), 2);
    }

    #[test]
    fn case_sensitive_count() {
        // 默认区分大小写：Count / count / COUNT 是三个词
        let f = count_words("Count count COUNT");
        assert_eq!(f["Count"], 1);
        assert_eq!(f["count"], 1);
        assert_eq!(f["COUNT"], 1);
    }
}