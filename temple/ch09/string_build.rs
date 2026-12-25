//! 样例：字符串拼接三法（第 9.2 节）
//! 运行：cargo run -p ch09 --bin string_build

fn main() {
    // 1. push_str / push：原地修改（推荐）
    let mut a = String::from("你好");
    a.push_str(", world");
    a.push('!');
    assert_eq!(a, "你好, world!");

    // 2. + 运算符：消费左操作数
    let s1 = String::from("Hello, ");
    let s2 = String::from("World");
    let s3 = s1 + &s2; // 实际上是 add(self, s: &str)
    assert_eq!(s3, "Hello, World");
    // s1 已被移动，不能再使用（见注释）
    // assert_eq!(s1, ...); // ❌ use of moved value
    assert_eq!(s2, "World"); // ✅ s2 只是被借用，还在

    // 3. format!：借用所有参数，不移动任何东西（最推荐）
    let x = String::from("Hello");
    let y = String::from("World");
    let z = format!("{x}, {y}!");
    assert_eq!(z, "Hello, World!");
    assert_eq!(x, "Hello"); // ✅ 三个都还在
    assert_eq!(y, "World");

    println!("string_build 样例运行通过");
}