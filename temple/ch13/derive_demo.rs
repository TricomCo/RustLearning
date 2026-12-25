//! 样例：derive 派生宏 —— 一键获得常用能力（第 13.1.3 节）
//! 运行：cargo run -p ch13 --bin derive_demo

// Debug: {:?} 打印；Clone: .clone() 深拷贝；PartialEq: ==/!=
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// Copy：栈上小类型赋值即拷贝（值语义）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Tiny(i32);

#[derive(Debug, PartialEq)]
enum Color {
    Red,
    Green,
    Blue,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone(); // Clone
    assert!(a == b); // PartialEq
    assert_ne!(a, Point { x: 2, y: 2 });

    // Debug 输出检查（不依赖 println 显示顺序）
    let dbg = format!("{a:?}");
    assert!(dbg.contains("Point"));
    assert!(dbg.contains("x: 1"));

    // Copy 语义：赋值即复制，原值仍可用
    let t1 = Tiny(7);
    let t2 = t1; // Copy，t1 依然有效
    assert_eq!(t1.0, 7);
    assert_eq!(t2.0, 7);
    assert!(t1 < Tiny(9)); // PartialOrd（Tiny(i32) 派生 Ord）

    // 枚举也能 derive
    let c = Color::Green;
    assert_ne!(c, Color::Red);
    assert_ne!(c, Color::Blue);

    println!("derive_demo 样例运行通过");
}