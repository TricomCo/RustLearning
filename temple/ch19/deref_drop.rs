//! 样例：Deref 与 Drop —— 智能指针的两根支柱（第 19.5 节）
//! 运行：cargo run -p ch19 --bin deref_drop
//! 说明：自定义 MyBox 演示 Deref 自动解引用；Droppy 演示 Drop 自动清理（RAII）。

use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

struct Droppy {
    _name: &'static str,
}

impl Drop for Droppy {
    fn drop(&mut self) {
        // 作用域结束时自动调用（测试中仅统计次数，避免刷屏）
        DROP_EVENTS.with(|c| c.set(c.get() + 1));
    }
}

thread_local! {
    static DROP_EVENTS: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

fn main() {
    // 1) Deref：*x 自动解引用到 i32
    let x = MyBox(9);
    assert_eq!(*x, 9);

    // 2) deref coercion：&MyBox<String> 可用作 &str（String 再 Deref 到 str）
    fn takes_str(s: &str) -> usize {
        s.len()
    }
    let boxed = MyBox(String::from("hi"));
    let len = takes_str(&boxed); // &MyBox<String> -> &String -> &str
    assert_eq!(len, 2);

    // 3) 标准库指针均实现 Deref：&Box<i32> 直接用作 &i32
    let plain = Box::new(42);
    fn takes_i32_ref(v: &i32) -> i32 {
        *v
    }
    assert_eq!(takes_i32_ref(&plain), 42);

    // 4) Drop：手动 drop 触发一次
    {
        let d = Droppy { _name: "first" };
        drop(d);
    }
    {
        let _d = Droppy { _name: "second" };
        // 作用域结束自动 drop
    }
    assert_eq!(DROP_EVENTS.with(|c| c.get()), 2);

    println!("deref_drop 样例运行通过");
}