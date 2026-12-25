//! 样例：if / else if / else —— 表达式可直接赋值（第 3.2 节）
//! 运行：cargo run -p ch03 --bin if_expr

fn main() {
    let n = 7;
    let desc = if n > 10 {
        "大于 10"
    } else if n > 5 {
        "在 6~10 之间"
    } else {
        "不超过 5"
    };
    assert_eq!(desc, "在 6~10 之间");

    // 三目运算符替代：if 表达式分配评级
    let score = 85;
    let grade = if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else {
        "C"
    };
    assert_eq!(grade, "B");

    // 数值类型：各分支必须类型一致
    let bonus = if score >= 80 { 100 } else { 0 };
    assert_eq!(bonus, 100);

    // 反例（编译错误演示）：
    // let bad = if true { 5 } else { "str" };  // mismatched types

    // if 里可以使用 mut + 块表达式做复杂逻辑
    let (a, b) = (3, 5);
    let bigger = if a > b { a } else { b };
    assert_eq!(bigger, 5);

    println!("if_expr 样例运行通过");
}