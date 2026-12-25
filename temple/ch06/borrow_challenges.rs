//! 样例：实战挑战 —— 用借用重写第 5 章的"八必错"（第 6 章实战）
//! 运行：cargo run -p ch06 --bin borrow_challenges
//! 说明：本文件有意使用 &String 对照第 6 章文档写法（生产建议 &str），
//! 因此为 ptr_arg 打开豁免；borrow_basics 里有同样的说明。

#![allow(clippy::ptr_arg)]

fn main() {
    // 挑战 1：不 clone，让函数借用
    let s = String::from("hi");
    let n = takes_ref(&s); // 借用，不移动
    assert_eq!(n, 2);
    assert_eq!(s, "hi"); // ✅ 可用

    // 挑战 1b：需要修改时用 &mut
    let mut s2 = String::from("hello");
    push_world(&mut s2);
    assert_eq!(s2, "hello, world!");

    // 挑战 2：返回借用（需要生命周期，第 7 章正式讲，这里先见）
    let longer = max_len(&s, &s2);
    assert_eq!(longer, &s2);

    // 借用的"读写锁"类比：
    // 多个 & 同时成立（读者可多人）：
    let r1 = &s;
    let r2 = &s;
    let readers: (&String, &String) = (r1, r2);
    assert_eq!(readers.0, readers.1);
    // 但 & 与 &mut 不能同时成立 —— 编译期保证，零运行时锁开销

    println!("borrow_challenges 样例运行通过");
}

fn takes_ref(s: &String) -> usize {
    s.len()
}

fn push_world(s: &mut String) {
    s.push_str(", world!");
}

// 生命周期标注：返回的引用与两个参数同寿（细节在第 7 章）
fn max_len<'a>(s1: &'a String, s2: &'a String) -> &'a String {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}