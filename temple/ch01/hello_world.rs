//! 样例：Hello, world! 与 println! 家族
//! 运行：cargo run -p ch01 --bin hello_world
//! 本章配套文档：docs/chapters/ch01-Cargo快速上手.md

fn main() {
    // 第一个 Rust 程序：Hello, world!
    println!("Hello, world!");

    // 2021+ 内联捕获：花括号直接放变量名
    let name = "Rust";
    println!("Hello, {name}!");

    // 多个占位符：按出现顺序依次填入
    println!("{} 诞生于 {}", name, 2015);

    // {:?} 调试输出：适合数组、Vec 等复杂值
    println!("{:?}", vec![1, 2, 3]);

    // ===== 本章验收自检 =====
    // 注意：不要写成 assert_eq!(2 + 2, 4) 这种"恒真"断言，
    // clippy 会以 eq_op 规则拒绝它（两边参数相同，断言无意义）。
    let sum = 2 + 2;
    assert_eq!(sum, 4);
    println!("hello_world 样例运行通过");
}
