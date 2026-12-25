//! 样例：loop / while / for + break/continue/标签（第 3.3 节）
//! 运行：cargo run -p ch03 --bin loops

fn main() {
    // ── loop：可带返回值 ──
    let mut n = 0;
    let result = loop {
        n += 1;
        if n == 10 {
            break n; // ⭐ break 带值返回
        }
    };
    assert_eq!(result, 10);

    // ── while ──
    let mut count = 3;
    while count != 0 {
        count -= 1;
    }
    assert_eq!(count, 0);

    // ── for + range ──
    let mut sum = 0;
    for i in 1..=5 {
        sum += i;
    }
    assert_eq!(sum, 15);

    // .rev() 倒序 + 收集结果
    let mut rev_sum = 0;
    for i in (0..5).rev() {
        rev_sum += i;
    }
    assert_eq!(rev_sum, 10); // 4+3+2+1+0

    // ── break/continue + 标签 ──
    let mut trace = String::new();
    'outer: for i in 0..5 {
        for j in 0..5 {
            if j == 3 {
                continue; // 跳过内层本次
            }
            if i == 2 {
                break 'outer; // 打破外层循环！
            }
            trace.push_str(&format!("{i},{j};"));
        }
    }
    // i=2 时 break，所以最多到 i=1 的全组合
    assert!(!trace.is_empty());
    assert!(trace.contains("0,0;"));
    assert!(trace.contains("1,4;"));
    assert!(!trace.contains("2,0;"));

    println!("loops 样例运行通过");
}