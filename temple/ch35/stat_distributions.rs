// 第35章 样例1：statrs 统计分布工具箱（PDF/CDF/矩/采样）
// rand 0.10 起模块 `distributions` 改名为 `distr`，trait 仍是 Distribution
use rand::distr::Distribution;
use statrs::distribution::{
    Binomial, Continuous, ContinuousCDF, Discrete, Normal, Poisson,
};
// statrs 的 mean/variance 来自 statistics::Distribution，与 rand 的 Distribution 同名，
// 故用例内完全限定语法调用（见下），不在此导入。

fn main() {
    // ---- 正态分布 ----
    let n = Normal::new(2.0, 3.0).unwrap();
    let p_at_mean = n.pdf(2.0);
    let c_at_mean = n.cdf(2.0);
    println!("Normal(2,3): pdf(2)={p_at_mean:.5}, cdf(2)={c_at_mean:.5}");
    // pdf(mean) = 1/(σ√(2π)); cdf(mean) = 0.5
    assert!((p_at_mean - 1.0 / (3.0 * (2.0 * std::f64::consts::PI).sqrt())).abs() < 1e-9);
    assert!((c_at_mean - 0.5).abs() < 1e-9);
    use statrs::statistics::Distribution as _;
    assert!((n.mean().unwrap() - 2.0).abs() < 1e-9);
    assert!((n.variance().unwrap() - 9.0).abs() < 1e-9);

    // ---- 二项分布 ----
    let b = Binomial::new(0.5, 10).unwrap();
    let p5 = b.pmf(5);
    let p_all = (0..=10).map(|k| b.pmf(k)).sum::<f64>();
    println!("Binomial(0.5,10): P(X=5)={p5:.5}, ΣP(x)={p_all:.5}");
    assert!((p5 - 0.24609375).abs() < 1e-9); // C(10,5)/2^10
    assert!((b.mean().unwrap() - 5.0).abs() < 1e-9); // np
    assert!((p_all - 1.0).abs() < 1e-9); // 概率总和为 1

    // ---- 泊松分布 ----
    let po = Poisson::new(3.0).unwrap();
    let pk = po.pmf(3);
    println!("Poisson(3): P(X=3)={pk:.5}");
    assert!((pk - (3f64.powi(3) * (-3.0f64).exp()) / 6.0).abs() < 1e-9);
    assert!((po.mean().unwrap() - 3.0).abs() < 1e-9);

    // ---- 大数定律采样验证：Normal(0,1)×1e5 的样本均值 -> 0 ----
    let distr = Normal::new(0.0, 1.0).unwrap();
    let mut rng = rand::rng(); // rand 0.10：thread_rng() 已移除，用 rand::rng()
    let n_samples = 100_000u32;
    let sum: f64 = (0..n_samples).map(|_| distr.sample(&mut rng)).sum();
    let sample_mean = sum / n_samples as f64;
    println!("Normal(0,1) 采样均值 = {sample_mean:.4}（理论 0）");
    assert!(sample_mean.abs() < 0.05, "样本均值偏差过大: {sample_mean}");

    // ---- 中心极限定理演示：12×Uniform 平均 ----
    let mut sum2 = 0.0f64;
    for _ in 0..200_000u32 {
        let avg: f64 = (0..12).map(|_| rand::random::<f64>()).sum::<f64>() / 12.0;
        sum2 += avg;
    }
    let grand_mean = sum2 / 200_000.0;
    println!("12-uniform 平均样本均值 = {grand_mean:.4}（应≈0.5）");
    assert!((grand_mean - 0.5).abs() < 0.01);

    println!("✅ stat_distributions 全部断言通过");
}