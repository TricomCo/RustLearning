// 第36章 样例3：Fischer-Burmeister 光滑互补函数与光滑牛顿
// 求解 NCP 问题：找 x、y 满足 x>=0, y>=0, x*y=0 的"互补形态"
use nalgebra::{DMatrix, DVector};

/// Fischer-Burmeister 光滑互补函数 φ(a,b; μ)
fn fb_smooth(a: f64, b: f64, mu: f64) -> f64 {
    a + b - (a - b).mul_add(a - b, 4.0 * mu * mu).sqrt()
}

/// 光滑化方程组：H_μ(x) = φ_μ(x, F(x))，这里演示 x²-2 的 NCP
/// 互补条件：x >= 0 且 F(x) = x² - 2 >= 0 且 x·F(x) = 0
/// 光滑近似: φ_μ(x, x²-2) = 0
fn h_mu(x: f64, mu: f64) -> f64 {
    fb_smooth(x, x * x - 2.0, mu)
}

/// 用牛顿解标量 H_μ(x)=0（对 μ 固定）
fn solve_scalar_hmus(x0: f64, mu: f64) -> f64 {
    let mut x = x0;
    for _ in 0..200 {
        let y = x * x - 2.0;
        let diff = x - y;
        let val = x + y - (diff * diff + 4.0 * mu * mu).sqrt();
        // 解析导数 d/dx: 1 + 2x - (1/2)*(2*(1-2x)*(x-y)) / sqrt(...)
        let denom = (diff * diff + 4.0 * mu * mu).sqrt();
        let dval = 1.0 + 2.0 * x - (diff * (1.0 - 2.0 * x)) / denom;
        if dval.abs() < 1e-12 {
            break; // 奇异，保持当前值
        }
        x -= val / dval;
        if val.abs() < 1e-12 {
            break;
        }
    }
    x
}

fn main() {
    // ---- 1. 光滑函数极限性质验证 ----
    let mu = 0.01;
    let v1 = fb_smooth(3.0, 0.0, mu);
    let v2 = fb_smooth(0.0, 0.0, mu); // 理论随 μ->0 趋于 0
    println!("φ(3,0;{mu}) = {v1}, φ(0,0;{mu}) = {v2}");
    // 封装版 h_mu(x;μ)=φ_μ(x, x²-2) 在 x=√2 附近取最小
    let h_at_root = h_mu((2.0f64).sqrt(), mu);
    let h_at_1 = h_mu(1.0, mu);
    println!("h_μ(√2)={h_at_root:.6}（应在 0 附近）, h_μ(1)={h_at_1:.6}");
    assert!(h_at_root.abs() < h_at_1.abs() && h_at_root.abs() < 1e-3, "h_μ 应在根附近取最小");
    // φ(0,0;μ) = -2μ：精确检查
    assert!((v2 - (-2.0 * mu)).abs() < 1e-12);
    // μ→0 时 φ(a,b) 趋近精确互补（a,b 一者必为 0）
    let mu_tiny = 1e-8;
    let v3 = fb_smooth(0.0, 2.0, mu_tiny);
    let v3_exact = 2.0f64 - (0.0f64 - 2.0f64).abs();
    assert!((v3 - v3_exact).abs() < 1e-4); // = 0

    // ---- 2. 均匀网格展示单调 μ -> 光滑解 ----
    for mu in [1e-1, 1e-2, 1e-3, 1e-6] {
        let x_sol = solve_scalar_hmus(1.5, mu);
        let x2 = x_sol * x_sol;
        println!("μ={mu:.0e}: x≈{x_sol:.6}, x²≈{x2:.6}, 互补乘积 x·(x²-2)≈{:.3e}", x_sol * (x2 - 2.0));
    }

    // ---- 3. 验证 μ→0 收敛到互补解：x 或 (x²-2) 趋于 0 ----
    let x_sol = solve_scalar_hmus(1.5, 1e-7);
    assert!((x_sol * (x_sol * x_sol - 2.0)).abs() < 1e-4, "互补条件应成立");
    // 实际解为 x = sqrt(2)（正整数侧），F=x²-2=0
    assert!((x_sol - (2.0f64).sqrt()).abs() < 1e-3);
    println!("✅ smooth_newton_fb 全部断言通过");

    // 附加：NCP 矩阵形式展示（结构说明）
    let m = DMatrix::from_row_slice(2, 2, &[1.0, 0.5, 0.4, 1.0]);
    let q = DVector::from_vec(vec![-3.0, -2.0]);
    println!("NCP 线性示例: M={m} q={q}（生产用 FB 光滑牛顿迭代求解）");
}