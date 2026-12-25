//! 样例：Rc 循环引用导致内存泄漏（第 21.1 节）
//! 运行：cargo run -p ch21 --bin cycle_leak
//! 说明：a→b、b→a 互指后，两个强引用计数永远无法归零 → Drop 永不执行 → 内存泄漏。
//!       泄漏是静默的：编译通过、不 panic，但内存悄悄占用。可观察 strong_count 证明。

use std::cell::RefCell;
use std::rc::Rc;

use List::{Cons, Nil};

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

fn main() {
    // a -> b: b 持有 a 的强引用
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));
    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    println!("初始: a strong={} b strong={}", Rc::strong_count(&a), Rc::strong_count(&b));
    assert_eq!(Rc::strong_count(&a), 2);
    assert_eq!(Rc::strong_count(&b), 1);

    // 形成环: a -> b（打印 a 的首字段，避免 dead_code 警告）
    if let Cons(val, link) = &*a {
        assert_eq!(*val, 5);
        *link.borrow_mut() = Rc::clone(&b);
    }
    assert_eq!(Rc::strong_count(&a), 2); // a: a自身 + b持有
    assert_eq!(Rc::strong_count(&b), 2); // b: b自身 + a持有

    println!("成环后: a strong={} b strong={}", Rc::strong_count(&a), Rc::strong_count(&b));

    // drop(b) 后: b 的强引用只减到 1（仍被 a 持有），无法归零 → 不释放
    drop(b);
    assert_eq!(Rc::strong_count(&a), 2); // a 依旧被 b 持有
    // 此时 a 和 b 之间的环永远无法断开 → 泄漏
    // 在真实代码里: 若 a、b 在堆上，长生命周期服务会持续膨胀

    println!("drop(b) 后 strong_count(a)={}，环内引用无法归零，内存泄漏发生。", Rc::strong_count(&a));

    // 反例对照：如果 a 也 drop，a 的强引用才会减到 1 但仍被 b 持有（环），依旧不释放
    drop(a);
    // a 变量被 move 释放后我们无法再查询；这里走到 main 末端，进程退出回收
    println!("cycle_leak 样例运行通过");
}