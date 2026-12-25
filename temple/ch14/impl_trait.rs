//! 样例：impl Trait —— 匿名具体类型返回（第 14.4 节）
//! 运行：cargo run -p ch14 --bin impl_trait

use std::fmt::Display;

// 返回 impl Display：编译期固定为某一个具体类型
fn make_text(n: i32) -> impl Display {
    // 所有分支必须返回同一具体类型，这里统一返回 string
    if n > 0 {
        format!("正数 {n}")
    } else {
        String::from("非正数")
    }
}

// impl Trait 作为参数：等价于 T: Display 的语法糖
fn print_both(a: impl Display, b: impl Display) -> String {
    format!("{a} and {b}")
}

fn main() {
    assert_eq!(make_text(5).to_string(), "正数 5");
    assert_eq!(make_text(-3).to_string(), "非正数");
    assert_eq!(print_both(1, "two"), "1 and two");

    println!("impl_trait 样例运行通过");
}