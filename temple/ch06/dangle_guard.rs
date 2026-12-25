//! 样例：悬垂引用 —— 编译器如何拒绝"返回已死值的引用"（第 6.4 节）
//! 运行：cargo run -p ch06 --bin dangle_guard

// 错误版本（注释展示，编译器会报 E0106）：
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s   // ERROR[E0106]: missing lifetime specifier
// }

// 正确修复：返回所有权转移
fn no_dangle(suffix: &str) -> String {
    let mut s = String::from("hello");
    s.push_str(suffix); // let 绑定参与变更，返回其所有权
    s
}

fn main() {
    let s = no_dangle(", world");
    assert_eq!(s, "hello, world");

    // 引用作为参数（借用），不返回引用，安全
    fn peek(s: &str, idx: usize) -> char {
        s.chars().nth(idx).unwrap_or('?')
    }
    assert_eq!(peek("Rust", 0), 'R');

    // 悬垂引用的 C 版等价问题，在这里根本写不出来：
    // 因为函数结束即 drop，编译器在借用检查阶段就直接拒绝
    println!("dangle_guard 样例运行通过");
}