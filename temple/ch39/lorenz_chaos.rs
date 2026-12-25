// 第39章 样例2：Lorenz 混沌系统 — 初值敏感性
fn lorenz(_t: f64, x: &[f64]) -> Vec<f64> {
    let (sigma, rho, beta) = (10.0, 28.0, 8.0 / 3.0);
    vec![
        sigma * (x[1] - x[0]),
        x[0] * (rho - x[2]) - x[1],
        x[0] * x[1] - beta * x[2],
    ]
}

fn rk4_step(
    f: impl Fn(f64, &[f64]) -> Vec<f64>,
    t: f64,
    h: f64,
    x: &[f64],
) -> Vec<f64> {
    let n = x.len();
    let k1 = f(t, x);
    let mut tmp = x.to_vec();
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
    (0..n)
        .map(|i| x[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
        .collect()
}

fn integrate(
    f: impl Fn(f64, &[f64]) -> Vec<f64>,
    init: Vec<f64>,
    t0: f64,
    t1: f64,
    h: f64,
) -> Vec<Vec<f64>> {
    let nstep = ((t1 - t0) / h).round() as usize;
    let mut x = init;
    let mut traj = Vec::with_capacity(nstep + 1);
    traj.push(x.clone());
    for k in 0..nstep {
        let t = t0 + k as f64 * h;
        x = rk4_step(&f, t, h, &x);
        traj.push(x.clone());
    }
    traj
}

fn main() {
    // ---- Lorenz 双初值对比 ----
    let base = vec![1.0, 1.0, 1.0];
    let perturbed = vec![1.000001, 1.0, 1.0]; // 十万分之一扰动
    let t1 = 30.0;
    let h = 0.01;
    let traj_a = integrate(lorenz, base, 0.0, t1, h);
    let traj_b = integrate(lorenz, perturbed, 0.0, t1, h);

    println!("Lorenz 模拟点数 = {}", traj_a.len());
    let last_a = traj_a.last().unwrap();
    let last_b = traj_b.last().unwrap();
    let dist = (last_a[0] - last_b[0]).powi(2)
        + (last_a[1] - last_b[1]).powi(2)
        + (last_a[2] - last_b[2]).powi(2);
    let dist = dist.sqrt();
    println!("t=30 时两轨迹距离 = {dist:.3}");
    println!("初值差 1e-6 -> 终态差近似混沌放大");

    // 混沌的判据：扰动在经典时间尺度内被显著放大（> k 倍皆可）
    // 理论上 Lyapunov 指数 sigma-1≈9，t=30 应放大成量级差异
    assert!(dist > 0.5, "应展示混沌敏感: dist={dist}");

    // 吸引子边界检查/轨道有界性：Lorenz 轨道落在一个有界集内
    let xmax = traj_a
        .iter()
        .map(|s| s[0])
        .fold(f64::MIN, f64::max);
    let z_max = traj_a.iter().map(|s| s[2]).fold(f64::MIN, f64::max);
    println!("x 范围到 {xmax:.2}, z 最高 {z_max:.2}（Lorenz 有界）");
    assert!(xmax < 100.0 && z_max < 100.0);

    // 轨迹输出前几个点供人工核对（数量限制下递减取样）
    for (i, s) in traj_a.iter().enumerate().take(5) {
        println!("t≈{:.2}: ({:.4}, {:.4}, {:.4})", i as f64 * h, s[0], s[1], s[2]);
    }

    println!("✅ lorenz_chaos 全部断言通过");
}