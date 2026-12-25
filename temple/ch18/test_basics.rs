//! 样例：单元测试基础 —— #[test]、断言宏、测试模块组织（第 18.1/18.2 节）
//! 运行：cargo run -p ch18 --bin test_basics
//! 单测：cargo test -p ch18 --bin test_basics

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greeting(name: &str) -> String {
    format!("Hello {name}!")
}

fn main() {
    // 运行时也验证一遍被测函数，保证 `cargo run` 可独立通过
    assert_eq!(add(2, 2), 4);
    assert!(greeting("Carol").contains("Carol"));
    println!("test_basics 样例运行通过（完整单测请运行 cargo test -p ch18 --bin test_basics）");
}

// ---- 测试模块：只在 cargo test 时编译 ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn add_not_equal() {
        assert_ne!(add(1, 1), 3);
    }

    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(result.contains("Carol"));
    }

    #[test]
    #[should_panic(expected = "explicit panic")]
    fn forced_fail() {
        panic!("explicit panic");
    }

    #[test]
    fn verbose_fail_message() {
        let got = add(1, 1);
        assert!(got == 2, "自定义信息: 预期2实际{got}");
    }
}