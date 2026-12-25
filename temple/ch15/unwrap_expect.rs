//! 样例：unwrap / expect / assert —— 何时用与何时别用（第 15.3-15.4 节）
//! 运行：cargo run -p ch15 --bin unwrap_expect

fn main() {
    // 能证明一定 Ok 的场景才 unwrap
    let n: i32 = "42".parse().unwrap();
    assert_eq!(n, 42);

    // expect 带上下文，调试更友好
    let m: i32 = "42".parse().expect("42 必然能被解析");
    assert_eq!(m, 42);

    // assert 族
    let a = 5;
    let sum = 1 + 1;
    assert!(a > 0, "a 必须 > 0，当前 {a}");
    assert_eq!(sum, 2);
    assert_ne!(a, 6);
    debug_assert!(a > 0); // 仅 debug 生效

    // 反例（不应运行，注释演示）：
    // let x: i32 = "abc".parse().unwrap();  // panic!
    // let y = Option::None.expect("有值才行"); // panic!

    println!("unwrap_expect 样例运行通过");
}