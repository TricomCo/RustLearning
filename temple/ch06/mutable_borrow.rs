//! 样例：借用规则二 —— 同一时刻最多一个可变借用（第 6.3 节）
//! 运行：cargo run -p ch06 --bin mutable_borrow

fn main() {
    // 正确：可变借用存活于块，结束后可以再借
    let mut s = String::from("hello");
    {
        let r = &mut s; // 唯一可变借用
        r.push_str(", world");
    } // r 结束（NLL）

    let t = &s; // ✅ 现在可以不可变借用了
    assert_eq!(t, "hello, world");

    // 多次顺序可变借用（NLL：上一借用最后一次使用后即结束）
    let mut v = vec![1, 2, 3];
    let r1 = &mut v;
    r1.push(4);
    let len1 = r1.len(); // r1 最后一次使用
    let r2 = &mut v;     // ✅ 新的可变借用合法
    r2.push(5);
    assert_eq!(len1, 4);
    assert_eq!(r2.len(), 5);

    // 非法组合演示（注释掉，避免编译失败演示反而挡住验证）：
    // let mut s2 = String::from("hey");
    // let r1 = &s2;       // 不可变
    // let r2 = &s2;       // 不可变
    // let r3 = &mut s2;   // ❌ second mutable borrow occurs here

    println!("mutable_borrow 样例运行通过");
}