//! 样例：实战 —— 温度换算器 + 九九乘法表（第 3 章实战任务）
//! 运行：cargo run -p ch03 --bin practical_check

fn f_to_c(f: f32) -> f32 {
    (f - 32.0) * 5.0 / 9.0
}

fn main() {
    // 温度换算
    let f = 100.0;
    let c = f_to_c(f);
    assert!((c - 37.7778).abs() < 0.001);
    let f2 = 32.0;
    assert!((f_to_c(f2) - 0.0).abs() < 0.001);
    let f3 = 212.0;
    assert!((f_to_c(f3) - 100.0).abs() < 0.001);

    // 九九乘法表：打印并统计行数与项数
    let mut rows = 0;
    let mut items = 0;
    for i in 1..=9u32 {
        for j in 1..=i {
            let p = j * i;
            print!("{j}*{i}={p}  ");
            items += 1;
        }
        println!();
        rows += 1;
    }
    println!("{f} F = {c} C");
    assert_eq!(rows, 9);
    assert_eq!(items, 45); // 1+2+...+9 = 45

    println!("practical_check 样例运行通过");
}