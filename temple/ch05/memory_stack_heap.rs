//! 样例：栈与堆的内存模型（第 5.1 节）
//! 运行：cargo run -p ch05 --bin memory_stack_heap

fn main() {
    // 栈上：编译期固定大小的基本类型
    let a = 5;        // i32: 4 字节
    let b = std::f64::consts::E;     // f64: 8 字节
    assert_eq!(std::mem::size_of_val(&a), 4);
    assert_eq!(std::mem::size_of_val(&b), 8);

    // String 是"栈上的胖指针 + 堆上的字符数据"
    let s = String::from("hello");
    // 栈上部分：ptr(8) + len(8) + capacity(8) = 24 字节
    assert_eq!(std::mem::size_of::<String>(), 24);
    // 堆上字符数据：能通过 len() 读到
    assert_eq!(s.len(), 5);
    assert!(s.capacity() >= 5);

    // Vec 同款：栈上 24 字节，堆上元素
    let v: Vec<u8> = Vec::with_capacity(100);
    assert_eq!(std::mem::size_of::<Vec<u8>>(), 24);
    assert_eq!(v.capacity(), 100);

    // 作用域结束自动 drop（规则 3）：花括号里的 String 在离开时被释放
    {
        let tmp = String::from("scope");
        assert_eq!(tmp.len(), 5);
    } // tmp 在此被 drop
    // 之后无法再访问 tmp（已被释放，且编译器也不允许）

    println!("memory_stack_heap 样例运行通过");
}