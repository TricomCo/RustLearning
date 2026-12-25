//! 样例：返回引用的经典报错与修复（第 5 章实战第 8 题，正式解法在第 7 章）
//! 运行：cargo run -p ch05 --bin return_ref_error
//! 关键：Rust 禁止返回指向已释放作用域内存的引用。

fn main() {
    // 错误版本（第 7 章会给出生命周期正确写法，此处故意注释展示 E0515）：
    // fn dangling() -> &'static str {
    //    let s = String::from("abc");
    //    &s   // ERROR[E0515]: cannot return reference to local variable s
    // }

    // 正确思路 1：把数据所有权返回（String 本身）
    fn good1() -> String {
        String::from("abc")
    }
    assert_eq!(good1(), "abc");

    // 正确思路 2：参数借用生命周期关联（第 7 章细节）
    fn good2(s: &str) -> &str {
        &s[..s.len()]
    }
    assert_eq!(good2("xyz"), "xyz");

    // 正确思路 3：返回'static 字面量
    fn good3() -> &'static str {
        "static literal"
    }
    assert_eq!(good3(), "static literal");

    println!("return_ref_error 样例运行通过");
}