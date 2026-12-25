//! 样例：整数类型全览 · 字面量 · 显式转换（第 2.2/2.5 节）
//! 运行：cargo run -p ch02 --bin int_types

fn main() {
    // ── 有符号 / 无符号 / 位宽矩阵 ──
    let _a: i8 = -128;
    let b: u8 = 255;
    let c: i64 = 9_223_372_036_854_775_807; // i64::MAX
    assert_eq!(u8::MAX, b);
    assert_eq!(i64::MAX, c);

    // ── 字面量：下划线 / 十六 / 八 / 二 / 字节 ──
    let big = 1_000_000;          // 下划线仅分隔，编译期忽略
    let hexv = 0xFF;              // 255
    let octv = 0o77;              // 63
    let binv = 0b1010;            // 10
    let bytv = b'A';              // 字节字面量 → u8 = 65
    assert_eq!(big, 1_000_000);
    assert_eq!(hexv, 255);
    assert_eq!(octv, 63);
    assert_eq!(binv, 10);
    assert_eq!(bytv, 65u8);

    // ── 默认类型 i32；索引相关 usize ──
    let x = 5;                    // 推断 i32
    let _t: i32 = x;
    let arr = [1u8, 2, 3];
    let len: usize = arr.len();
    assert_eq!(len, 3);

    // ── Rust 无隐式转换：混合运算必须 as 显式转 ──
    let n: u16 = 300;
    let m = n as u8;              // 截断: 300 mod 256 = 44
    assert_eq!(m, 44);
    let f = 3.7_f64 as i32;       // 截断小数部分
    assert_eq!(f, 3);
    let sum = 1u8 + 2u8;          // 同类型可直接加
    assert_eq!(sum, 3);

    // ── parse 需要类型标注 ──
    let parsed: u32 = "42".parse().expect("应能解析");
    assert_eq!(parsed, 42);
    let f64_ok = "3.14".parse::<f64>().is_ok();
    let i32_fail = "3.14".parse::<i32>().is_err();
    assert!(f64_ok && i32_fail);

    println!("int_types 样例运行通过");
}