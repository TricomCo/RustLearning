//! 样例：任务实战 —— 单词内引用与常见陷阱复盘（第 7 章实战）
//! 运行：cargo run -p ch07 --bin lifetime_pitfalls

fn main() {
    // 任务1：补全生命周期（结构体 Book）
    struct Book<'a> {
        title: &'a str,
    }
    impl<'a> Book<'a> {
        fn title(&self) -> &str {
            self.title
        }
    }
    let book = Book { title: "Rust in Action" };
    assert_eq!(book.title(), "Rust in Action");

    // 任务2：读懂 E0106 —— 为什么 longest 必须标注
    // 因为有两个输入引用，省略规则 2 无法判断返回值来自谁
    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() { x } else { y }
    }
    let (a, b) = ("rust", "ownership");
    assert_eq!(longest(a, b), "ownership");

    // 陷阱反思1：'static 滥用
    // 正确用法：确实永久存在才用 'static
    let words: &[&'static str] = &["aa", "bb"];
    assert_eq!(words.len(), 2);

    // 陷阱反思2：生命周期与借用规则叠加 —— 返回自借用不安全
    // fn f<'a>(x: &'a str) -> &'a str { &x[..1] }  // 运行时 slice
    fn first_char(s: &str) -> Option<char> {
        s.chars().next()
    }
    assert_eq!(first_char("Rust"), Some('R'));

    println!("lifetime_pitfalls 样例运行通过");
}