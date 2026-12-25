//! 样例：生命周期省略规则（第 7.3 节）
//! 运行：cargo run -p ch07 --bin elision
//! 说明：本文件有意同时演示"手写标注"与"省略"，需豁免 needless_lifetimes。

#![allow(clippy::needless_lifetimes)]

fn main() {
    // 规则2：单个输入生命周期自动赋给输出 —— 无需写标注
    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }
    let sent = "hello rust world";
    assert_eq!(first_word(sent), "hello");

    // 等价于手写版（编译器会提示其实可以省略，这里保留用于教学对照）
    fn first_word_explicit<'a>(s: &'a str) -> &'a str {
        s.split_whitespace().next().unwrap_or("")
    }
    assert_eq!(first_word_explicit(sent), "hello");

    // 规则1：多个参数各得一个生命周期（无返回值引用时省略安全）
    fn count_letters(x: &str, y: &str) -> usize {
        x.len() + y.len()
    }
    assert_eq!(count_letters("ab", "cde"), 5);

    // 规则3：&self 方法自动继承 self 的寿命 —— 无需标注
    // 见 struct_lifetime 样例的 getter。

    println!("elision 样例运行通过");
}