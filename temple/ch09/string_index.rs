//! 样例：String 为什么不能按索引取值（第 9.3 节）
//! 运行：cargo run -p ch09 --bin string_index

fn main() {
    // UTF-8 字节序列，不是字符数组
    let s = String::from("你好Rust");
    // "你好" 各占 3 字节，Rust 占 4 字节
    assert_eq!(s.len(), 10); // 3 + 3 + 4 = 10 字节
    // 字符数：6
    assert_eq!(s.chars().count(), 6);

    // 不能 s[0]：
    // let c = s[0];   // ❌ the type String cannot be indexed by integer

    // 迭代字符（Unicode 标量）
    let chars: Vec<char> = s.chars().collect();
    assert_eq!(chars, vec!['你', '好', 'R', 'u', 's', 't']);

    // 迭代字节
    let bytes: Vec<u8> = s.bytes().collect();
    assert_eq!(bytes.len(), 10);
    assert_eq!(bytes[0], 0xE4); // '你' 的第一字节

    // 按字符位置获取
    assert_eq!(s.chars().nth(3), Some('u'));

    // 安全的范围切片：不要跨越字符边界
    let sub = &s[0..3]; // ✅ "你"（3 字节）
    assert_eq!(sub, "你");
    // let bad = &s[0..1];  // ❌ panic: byte index 1 is not a char boundary

    // 用 is_char_boundary 检查边界
    assert!(s.is_char_boundary(0));
    assert!(s.is_char_boundary(3));
    assert!(!s.is_char_boundary(1));

    println!("string_index 样例运行通过");
}