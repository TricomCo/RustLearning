//! 样例：Vec 动态数组 —— 创建、取值、遍历、增删改查（第 10.1 节）
//! 运行：cargo run -p ch10 --bin vec_basics
//! 说明：教学上需要展示 Vec::new() + push 与 ec! 宏，故豁免两个相关 lint。

#![allow(clippy::vec_init_then_push, clippy::useless_vec)]

fn main() {
    // 创建（多种方式）
    let mut v: Vec<i32> = Vec::new(); // 空 Vec
    v.push(1);
    v.push(2);
    v.push(3);

    let v2 = vec![1, 2, 3]; // 宏创建（推荐）
    let v3 = vec![0; 10]; // 10 个 0

    assert_eq!(v, v2);
    assert_eq!(v3.len(), 10);

    // 取值：索引（越界 panic） vs get()（返回 Option）
    let vx = vec![10, 20, 30];
    let first = &vx[0];
    assert_eq!(first, &10);
    let second = vx.get(1);
    assert_eq!(second, Some(&20));
    assert_eq!(vx.get(99), None); // ✅ 不 panic

    // 遍历三种方式
    let mut nums = vec![1, 2, 3];
    // &v 遍历引用
    let total: i32 = nums.iter().copied().sum();
    assert_eq!(total, 6);
    // &mut v 修改
    for x in &mut nums {
        *x += 10;
    }
    assert_eq!(nums, vec![11, 12, 13]);
    // 消费 v
    let consumed: i32 = nums.into_iter().sum();
    assert_eq!(consumed, 36);

    // 增删改查
    let mut w = vec![1, 2, 3];
    w.push(4);
    assert_eq!(w.pop(), Some(4));
    w.insert(1, 99);
    assert_eq!(w, vec![1, 99, 2, 3]);
    w.remove(0);
    assert_eq!(w, vec![99, 2, 3]);
    w.sort();
    assert_eq!(w, vec![2, 3, 99]);

    // 借用冲突与修复：Copy 值直接复制避免冲突
    let mut b = vec![1, 2, 3, 4, 5];
    let first = b[0]; // i32 是 Copy，直接复制
    b.push(6); // ✅ 不冲突
    assert_eq!(first, 1);
    assert_eq!(b.len(), 6);

    println!("vec_basics 样例运行通过");
}