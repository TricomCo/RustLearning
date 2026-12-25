//! 样例：'static 生命周期（第 7.5 节）
//! 运行：cargo run -p ch07 --bin static_demo

fn main() {
    // 字符串字面量类型就是 &'static str
    let s: &'static str = "hello";
    assert_eq!(s, "hello");

    // 普通 String 可以生成 'static 引用吗？不能直接转。
    // 只能通过 Box::leak 泄露到程序结束（谨慎使用）：
    let leaked: &'static str = Box::leak(String::from("leaked").into_boxed_str());
    assert_eq!(leaked, "leaked");

    // const 与 static 项也具有 'static 生命周期
    const GREETING: &str = "hi";
    static COUNTER: i32 = 42;
    assert_eq!(GREETING, "hi");
    assert_eq!(COUNTER, 42);

    // 反例：不能把普通局部引用随便当作 'static（依赖借用规则）
    // fn takes_static(s: &'static str) -> usize { s.len() }
    // let local = String::from("local");
    // takes_static(&local);  // ERROR[E0597]: local dropped here while still borrowed

    println!("static_demo 样例运行通过");
}