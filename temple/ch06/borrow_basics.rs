//! 样例：引用的本质 —— 只借不转移所有权（第 6.1 节）
//! 运行：cargo run -p ch06 --bin borrow_basics
//! 说明：为忠实对照第 6 章文档中的 &String 写法，
//! 仅在文档演示处允许 clippy::ptr_arg（生产代码应使用 &str）。

#![allow(clippy::ptr_arg)]

fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    // 传引用：所有权不被拿走
    let s = String::from("hello");
    let n = length(&s);
    assert_eq!(n, 5);
    assert_eq!(s, "hello"); // ✅ s 仍然可用

    // 引用本身实现了 Copy：复制引用不移动底层数据
    let r1 = &s;
    let r2 = r1; // 拷贝引用，不出借底层
    assert_eq!((r1, r2), (&s, &s));

    // 正常用法：&str 才是推荐签名（clippy 视角）
    fn len_str(s: &str) -> usize {
        s.len()
    }
    assert_eq!(len_str("hi"), 2);

    println!("borrow_basics 样例运行通过");
}