//! 样例：语句 statement vs 表达式 expression（第 3.1.3 节）
//! 运行：cargo run -p ch03 --bin statement_expression

fn main() {
    // 语句：执行动作，没有值，末尾分号
    let x = 5;
    assert_eq!(x, 5);

    // 表达式：有值，可赋值/返回，可无分号
    // 块 { ... } 的值 = 最后一行表达式的值
    let y = {
        let a = 3;       // 语句
        let b = 4;       // 语句
        a * b            // 表达式，块的值 = 12（无分号）
    };
    assert_eq!(y, 12);

    // 分号可以"丢弃"表达式值，使其变为 ()
    // （clippy 会拒绝无效果语句演示，错误版本见本章「常见陷阱速查」：
    //   let z = { 5; };   // z 的类型是 ()，而不是 i32
    //   fn bad() -> i32 { 5; }  // expected i32, found ()）

    assert_eq!(value(), 42);
    assert_eq!(return_unit(), ());

    // 三元/if 表达式等价演示：块可直接内联进表达式
    let n = if x > 0 { 0 } else { 5 };
    assert_eq!(n, 0);

    println!("statement_expression 样例运行通过");
}

fn value() -> i32 {
    let inner = 40;
    inner + 2 // 表达式，无分号 => 42
}

fn return_unit() {
    // 无 -> 类型，默认返回 ()
    let _ = 5;
}