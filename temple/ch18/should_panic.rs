//! 样例：should_panic 与返回 Result 的测试（第 18.1.2 节）
//! 运行：cargo run -p ch18 --bin should_panic
//! 单测：cargo test -p ch18 --bin should_panic
//! 说明：错误路径用 #[should_panic]；可失败测试返回 Result 用 `?` 而非 panic。

fn compute_div(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero!");
    }
    a / b
}

fn parse_or_err(s: &str) -> Result<u32, String> {
    s.parse::<u32>().map_err(|_| format!("无法解析: {s}"))
}

fn main() {
    assert_eq!(compute_div(6, 2), 3);
    assert_eq!(parse_or_err("42"), Ok(42));
    // 运行时模拟捕获 panic，验证除零确实触发
    let r = std::panic::catch_unwind(|| compute_div(1, 0));
    assert!(r.is_err());
    println!("should_panic 样例运行通过（完整单测请运行 cargo test -p ch18 --bin should_panic）");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "division by zero")]
    fn div_zero_panics() {
        let _ = compute_div(1, 0);
    }

    #[test]
    fn parse_ok() -> Result<(), String> {
        let n = parse_or_err("42")?;
        assert_eq!(n, 42);
        Ok(())
    }

    #[test]
    fn parse_bad() {
        assert!(parse_or_err("abc").is_err());
    }

    #[test]
    #[ignore = "演示 @ignore：需显式 cargo test -- --ignored"]
    fn slow_ignored() {
        assert_eq!(2 + 2, 4);
    }
}