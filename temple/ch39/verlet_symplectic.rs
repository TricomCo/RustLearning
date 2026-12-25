// 第39章 样例3：Verlet 辛积分 —— 能量保持（哈密顿系统）
/// 一维简谐振子 F = -ω²x，解析解 x = cos(ωt)，总能量恒定
fn force_ho(x: &[f64]) -> Vec<f64> {
    let omega: f64 = 2.0;
    vec![-omega * omega * x[0]] // 一维
}

/// Verlet（蛙跳式）：先半加速，再整步移，再半加速
fn verlet(
    force: impl Fn(&[f64]) -> Vec<f64>,
    mut x: Vec<f64>,
    mut v: Vec<f64>,
    h: f64,
    steps: usize,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = x.len();
    let mut energy_track = Vec::new();
    for _ in 0..steps {
        let a1 = force(&x);
        for i in 0..n {
            v[i] += 0.5 * h * a1[i];
        }
        for i in 0..n {
            x[i] += h * v[i];
        }
        let a2 = force(&x);
        for i in 0..n {
            v[i] += 0.5 * h * a2[i];
        }
        // E = 0.5v² + 0.5ω²x²（振子）
        let e = 0.5 * v[0] * v[0] + 0.5 * 4.0 * x[0] * x[0];
        energy_track.push(e);
    }
    (x, v, energy_track)
}

fn main() {
    let omega: f64 = 2.0;
    // 初始条件：x0=1, v0=0，E0 = 0.5*1*4 = 2
    let (x_end, v_end, e_track) = verlet(force_ho, vec![1.0], vec![0.0], 0.01, 5000);
    let e0 = 2.0;
    let e_final = *e_track.last().unwrap();
    println!("简谐振子 Verlet: x(50) = {:.6}, v(50) = {:.6}", x_end[0], v_end[0]);
    println!("能量: 初始 = {e0}, 5000 步后 = {e_final:.10}");
    let drift = (e_final - e0).abs();
    println!("能量漂移 = {drift:.2e}");
    // 辛积分保能量：数千步后漂移仍远小于解析能量尺度（对比 RK4 的非辛方法会系统性漂移）
    assert!(drift < 0.05, "Verlet 应近似能量守恒，漂移 {drift}");
    assert!(
        (x_end[0] - (omega * 50.0).cos()).abs() < 0.5,
        "长时相位虽漂移但幅度保持"
    );

    // 解析解对照：x(50) = cos(2*50) 周期 2π/2 = π，50 = 15.915π…
    let ana = (omega * 50.0).cos() + 1e-9; // 与初始条件一致：x=cos(ωt)
    let phase_err = (x_end[0] - ana).abs();
    println!("解析对照误差 = {phase_err:.2e}（时间累积会导致相位误差，能量不变）");

    // ---- 对比说明：RK4 等非辛方法长时模拟会能量漂移，这里不再重复实现 ----
    // 说明性输出
    println!("能量守恒检查: max 值 = {:.6}", e_track.iter().cloned().fold(f64::MIN, f64::max));

    println!("✅ verlet_symplectic 全部断言通过");
}