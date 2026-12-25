// 第31章 样例5：论文数据预处理套路（mean/std/min/max + z-score + CSV）
use ndarray::{s, Array1};

fn main() {
    // 1. 生成 1000 个标准正态近似（12个均匀数均值 - 6 的经典近似）
    let approx_normal: Vec<f64> = (0..1000)
        .map(|_| {
            let sum: f64 = (0..12).map(|_| rand::random::<f64>()).sum();
            sum - 6.0
        })
        .collect();
    let data = Array1::from(approx_normal);

    // 2. mean / std / min / max（ndarray 原生没给 std，手动算）
    let mean = data.mean().unwrap();
    let variance_sum: f64 = data.iter().map(|&x| (x - mean) * (x - mean)).sum();
    let std = (variance_sum / data.len() as f64).sqrt();
    let min = data.iter().fold(f64::INFINITY, |acc, &x| acc.min(x));
    let max = data.iter().fold(f64::NEG_INFINITY, |acc, &x| acc.max(x));
    println!("n={} mean={:.4} std={:.4} min={:.3} max={:.3}", data.len(), mean, std, min, max);

    // 12个均匀数近似法方差接近 1.0，断言均值与 std 近似
    assert!((mean).abs() < 0.15, "均值异常: {}", mean);
    assert!((std - 1.0).abs() < 0.15, "std 异常: {}", std);

    // 3. z-score 标准化: (x - mean) / std
    let z = data.mapv(|x| (x - mean) / std);
    let z_mean = z.mean().unwrap();
    let z_var: f64 = z.iter().map(|&x| x * x).sum::<f64>() / z.len() as f64;
    println!("z-score: mean≈{:.5} variance≈{:.4}", z_mean, z_var);
    assert!(z_mean.abs() < 0.05);
    assert!((z_var - 1.0).abs() < 0.15);

    // 4. 按索引切片取前 100 个 -> 写 CSV
    let head = data.slice(s![0..100]);
    let mut csv = String::from("index,value\n");
    for (i, &v) in head.iter().enumerate() {
        csv.push_str(&format!("{},{:.6}\n", i, v));
    }
    // 写文件（当前工作目录）
    let path = "ch31_preprocessed.csv";
    std::fs::write(path, &csv).expect("写入 CSV 失败");
    println!("已写出前100条到 {path}");
    let back = std::fs::read_to_string(path).unwrap();
    assert_eq!(back.lines().count(), 101, "1 表头 + 100 数据行");
    // 清理临时文件，保持样例目录干净
    std::fs::remove_file(path).unwrap();

    println!("✅ preprocessing 全部断言通过");
}