//! 样例：String 与 &str —— 一个在堆、一个只是视图（第 9.1 节）
//! 运行：cargo run -p ch09 --bin string_str

fn main() {
    let s: String = String::from("hello"); // 拥有数据（堆）
    let t: &str = "world";                 // 字面量 &'static str
    let sl: &str = &s;                     // 借 s 的视图

    assert_eq!(s, "hello");
    assert_eq!(t, "world");
    assert_eq!(sl, "hello");

    // 大小对比：String 本身 24 字节（指针对、len、cap）
    assert_eq!(std::mem::size_of::<String>(), 24);
    // &str 是 ptr+len 胖指针，也占 16 字节
    assert_eq!(std::mem::size_of::<&str>(), 16);

    // String 拥有 → 可以移动；&str 借用 → 只能跟随原数据
    let s2 = s; // 所有权转移
    assert_eq!(s2, "hello");

    // 字面量存储于可执行镜像，具有 'static 生命周期
    let lit: &'static str = "literal";
    assert_eq!(lit, "literal");

    println!("string_str 样例运行通过");
}