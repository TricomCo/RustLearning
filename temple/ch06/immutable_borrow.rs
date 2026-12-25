//! 样例：借用规则一 —— 任意多个不可变借用（第 6.2 节）
//! 运行：cargo run -p ch06 --bin immutable_borrow

fn main() {
    let s = String::from("hello");
    let a = &s; // 不可变借用 1
    let b = &s; // 不可变借用 2
    let c = &s; // 不可变借用 3
    assert_eq!((a, b, c), (&s, &s, &s)); // 三人同时只读

    // 传多个引用给函数同样没问题（&str 是推荐的切片写法）
    fn fst(a: &str, b: &str) -> usize {
        a.len() + b.len()
    }
    assert_eq!(fst(&s, &s), 10);

    // 但不可变借用期间，所有者不能修改（冲突，见 mutable_borrow）
    // 下一行若编译运行会报错，已注释：
    // s.push_str("xx");  // ERROR tried to borrow as mutable while immutably borrowed

    println!("immutable_borrow 样例运行通过");
}