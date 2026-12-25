//! 样例：实战 —— 用迭代器统计和/均值/最大值/最小（第 11 章实战扩展）
//! 运行：cargo run -p ch11 --bin stats_pipeline

fn main() {
    let nums = [3.0_f64, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0];

    // map/fold 实现
    let n = nums.len() as f64;
    let sum: f64 = nums.iter().fold(0.0, |acc, x| acc + x);
    let mean = sum / n;
    let max = nums.iter().copied().fold(f64::MIN, |a, b| a.max(b));
    let min = nums.iter().copied().fold(f64::MAX, |a, b| a.min(b));

    assert_eq!(sum, 31.0);
    assert_eq!(mean, sum / 8.0);
    assert_eq!(max, 9.0);
    assert_eq!(min, 1.0);

    // enumerate 输出"第 N 个"
    let labeled: Vec<String> = nums.iter().enumerate().map(|(i, x)| format!("第{}个:{x}", i + 1)).collect();
    assert_eq!(labeled[0], "第1个:3");

    // filter + take 找到前 3 个大于 2 的数
    let top: Vec<f64> = nums.iter().copied().filter(|x| *x > 2.0).take(3).collect();
    assert_eq!(top, vec![3.0, 4.0, 5.0]);

    // 用迭代器求方差的小例子：所有数据离均差的平方的均值
    let var: f64 = nums
        .iter()
        .map(|x| (x - mean) * (x - mean))
        .sum::<f64>()
        / n;
    assert!(var > 0.0);

    println!("stats_pipeline 样例运行通过");
}