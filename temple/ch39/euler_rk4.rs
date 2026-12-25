// 第39章 样例1：欧拉 vs RK4 精度对比
/// f(t, x) -> dx/dt，标量系统 API
/// 注意：用「步数」计数而非 `while t < t1`，避免浮点累加导致多走/少走一步
fn euler(
    f: impl Fn(f64, &[f64]) -> Vec<f64>,
    t0: f64,
    t1: f64,
    h: f64,
    mut x: Vec<f64>,
) -> Vec<Vec<f64>> {
    let n = x.len();
    let nstep = ((t1 - t0) / h).round() as usize;
    let mut traj = Vec::with_capacity(nstep + 1);
    traj.push(x.clone());
    for k in 0..nstep {
        let t = t0 + k as f64 * h;
        let dx = f(t, &x);
        for i in 0..n {
            x[i] += h * dx[i];
        }
        traj.push(x.clone());
    }
    traj
}

fn rk4(
    f: impl Fn(f64, &[f64]) -> Vec<f64>,
    t0: f64,
    t1: f64,
    h: f64,
    mut x: Vec<f64>,
) -> Vec<Vec<f64>> {
    let n = x.len();
    let nstep = ((t1 - t0) / h).round() as usize;
    let mut traj = Vec::with_capacity(nstep + 1);
    traj.push(x.clone());
    for k in 0..nstep {
        let t = t0 + k as f64 * h;
        let k1 = f(t, &x);
        let mut tmp = x.clone();
        for i in 0..n {
            tmp[i] = x[i] + 0.5 * h * k1[i];
        }
        let k2 = f(t + 0.5 * h, &tmp);
        for i in 0..n {
            tmp[i] = x[i] + 0.5 * h * k2[i];
        }
        let k3 = f(t + 0.5 * h, &tmp);
        for i in 0..n {
            tmp[i] = x[i] + h * k3[i];
        }
        let k4 = f(t + h, &tmp);
        for i in 0..n {
            x[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
        traj.push(x.clone());
    }
    traj
}

// 例：d x/dt = x（指数增长）
fn exp_ode(_t: f64, x: &[f64]) -> Vec<f64> {
    vec![x[0]]
}

fn main() {
    // ---- 欧拉 vs RK4 对比----
    let e_h = 0.1;
    let eul = euler(exp_ode, 0.0, 1.0, e_h, vec![1.0]);
    let rk = rk4(exp_ode, 0.0, 1.0, e_h, vec![1.0]);
    let exact = std::f64::consts::E;

    println!("欧拉 x(1.0) = {:.6}  (解析 {exact:.6})", eul.last().unwrap()[0]);
    println!("RK4  x(1.0) = {:.6}  (解析 {exact:.6})", rk.last().unwrap()[0]);

    let err_e = (eul.last().unwrap()[0] - exact).abs();
    let err_rk = (rk.last().unwrap()[0] - exact).abs();
    println!("欧拉误差 = {err_e:.3e}, RK4 误差 = {err_rk:.3e}");
    // h=0.1 时 RK4 实际误差约 2e-6（欧拉是 1.2e-1），已是 4 位有效数字精确
    assert!(err_rk < 1e-4, "RK4 应几乎精确: {err_rk}");
    assert!(err_e > err_rk, "欧拉应明显更差");

    // ---- RK4 收敛阶验证：h 减半误差约减 16 倍（4阶）----
    let rk_fine = rk4(exp_ode, 0.0, 1.0, e_h / 2.0, vec![1.0]);
    let err_fine = (rk_fine.last().unwrap()[0] - exact).abs();
    let ratio = err_rk / err_fine;
    println!("h/2 后误差比 ≈ {ratio:.1}（4阶方法理论 ~16）");
    assert!(ratio > 10.0, "RK4 应为 4 阶收敛，观测到 {ratio}");

    // ---- 摆（二阶 ODE 化一阶系统）----
    // θ'' = -sin(θ), theta(0)=0.1, theta'(0)=0
    let pendulum = |_t: f64, x: &[f64]| -> Vec<f64> { vec![x[1], -x[0].sin()] };
    let pend = rk4(pendulum, 0.0, 10.0, 0.01, vec![0.1, 0.0]);
    let n = pend.len();
    println!("摆模拟点 = {n}");
    // 能量近似守恒：E = 1/2*ω² - cosθ + const
    let e0 = 0.5 * pend[0][1] * pend[0][1] - pend[0][0].cos();
    let e_end = 0.5 * pend[n - 1][1] * pend[n - 1][1] - pend[n - 1][0].cos();
    println!("摆能量 初 = {e0:.6} 末 = {e_end:.6}（RK4 长时会有微漂移）");
    assert!((e_end - e0).abs() < 0.05, "短时能量漂移不应过大");

    println!("✅ euler_rk4 全部断言通过");
}