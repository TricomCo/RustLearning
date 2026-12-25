//! 样例：Weak<T> 基础 —— downgrade / upgrade / 计数（第 21.2 节）
//! 运行：cargo run -p ch21 --bin weak_basics
//! 说明：Weak 不阻止 Drop；upgrade() 返回 Option<Rc>，强引用没了就会 None。

use std::rc::{Rc, Weak};

fn main() {
    // 1) downgrade 降级 + 计数观察
    let strong = Rc::new(5);
    let weak: Weak<i32> = Rc::downgrade(&strong);
    assert_eq!(Rc::strong_count(&strong), 1); // 强引用仍只有 1
    assert_eq!(Rc::weak_count(&strong), 1); // 弱引用 +1

    // 2) 强引用还在 → upgrade 返回 Some
    let v = weak.upgrade().expect("值还在");
    assert_eq!(*v, 5);

    // 3) 释放强引用后 → upgrade 返回 None（不是悬垂指针！）
    drop(v);
    drop(strong);
    assert!(weak.upgrade().is_none());
    // 释放后 weak_count 也归零
    // Rc::strong_count 需要在引用仍存在时才能查询，这里不再查询

    // 4) 弱引用无法阻止释放：演示体现在上面第 3 步

    println!("weak_basics 样例运行通过");
}