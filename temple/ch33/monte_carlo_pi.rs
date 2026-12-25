// 第33章 样例2：蒙特卡洛法估算 π（并行随机抽样）
use rayon::prelude::*;

/// 用 rand::random 顶层函数在每个 worker 内独立抽样 → 无共享随机流
fn pi_estimate(total_points: u32) -> f64 {
    let hits: u32 = (0..total_points)
        .into_par_iter()
        .map(|_| {
            let x: f64 = rand::random();
            let y: f64 = rand::random();
            if x * x + y * y <= 1.0 { 1 } else { 0 }
        })
        .sum();
    4.0 * hits as f64 / total_points as f64
}

fn main() {
    let n = 2_000_000u32;
    let est = pi_estimate(n);
    println!("π ≈ {est:.5}（样本 {n}）");

    // 断言：误差应在 1% 内（样本足够大）
    let error = (est - std::f64::consts::PI).abs() / std::f64::consts::PI;
    println!("相对误差 = {:.4}%", error * 100.0);
    assert!(error < 0.01, "误差过大：{est}");

    // 两层并行 + 内置线程池信息展示
    println!("当前线程池最小/n 线程数: {:?}", rayon::current_num_threads());
    assert!(rayon::current_num_threads() >= 1);

    println!("✅ monte_carlo_pi 全部断言通过");
}