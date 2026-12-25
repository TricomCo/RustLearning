//! 样例：生命周期为什么存在 —— longest 的悬垂问题（第 7.1/7.2 节）
//! 运行：cargo run -p ch07 --bin longest_basic

// 错误版本（注释展示，编译器报 E0106 #missing lifetime specifier#）：
// fn bad_longest(x: &str, y: &str) -> &str {
//     if x.len() > y.len() { x } else { y }
// }

// 正确版本：'a 统一关联两个参数与返回值
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let x = String::from("long string");
    let result;
    {
        let y = String::from("short");
        result = longest(x.as_str(), y.as_str());
        // 块内 result 合法（'a = 二者中较短的 y 的生命期）
        // longest 返回较长者，这里较长的是 x
        assert_eq!(result, "long string");
    }
    // 走出块的 result 理论上不可用（借用语块内结束），所以此样例在主函数内
    // 用生命周期更长的两个参数重新做一次安全演示：
    let a = String::from("abc");
    let b = String::from("qrst");
    let longer = longest(&a, &b);
    assert_eq!(longer, "qrst");

    // 生命周期只影响编译期，不影响运行（零成本）
    println!("longest_basic 样例运行通过");
}