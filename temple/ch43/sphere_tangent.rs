// 第43章 样例2：流形局部建模 —— S²切向量 / 环面参数化
/// S² 参数化：(u, v) -> (cos v cos u, cos v sin u, sin v)
fn sphere_point(u: f64, v: f64) -> [f64; 3] {
    [v.cos() * u.cos(), v.cos() * u.sin(), v.sin()]
}

/// 切向量通过参数导数（中心差分，等价 ch37 AD 精度）
fn tangent_u(u: f64, v: f64) -> [f64; 3] {
    let du = 1e-7;
    let p1 = sphere_point(u + du, v);
    let p0 = sphere_point(u - du, v);
    [
        (p1[0] - p0[0]) / (2.0 * du),
        (p1[1] - p0[1]) / (2.0 * du),
        (p1[2] - p0[2]) / (2.0 * du),
    ]
}

fn tangent_v(u: f64, v: f64) -> [f64; 3] {
    let dv = 1e-7;
    let p1 = sphere_point(u, v + dv);
    let p0 = sphere_point(u, v - dv);
    [
        (p1[0] - p0[0]) / (2.0 * dv),
        (p1[1] - p0[1]) / (2.0 * dv),
        (p1[2] - p0[2]) / (2.0 * dv),
    ]
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 环面 T² 参数化：x=(R+r cosv)cosu ...
fn torus_point(u: f64, v: f64, r: f64, rbig: f64) -> [f64; 3] {
    [
        (rbig + r * v.cos()) * u.cos(),
        (rbig + r * v.cos()) * u.sin(),
        r * v.sin(),
    ]
}

fn main() {
    // ---- S² 上切向量正交性与范数 ----
    let (u, v) = (0.7, 1.0);
    let p = sphere_point(u, v);
    let tu = tangent_u(u, v);
    let tv = tangent_v(u, v);
    // 切向量与径向(位置向量)正交
    let dot_pu = dot(&p, &tu);
    let dot_pv = dot(&p, &tv);
    println!("p·Tu = {dot_pu:.3e}, p·Tv = {dot_pv:.3e}（应≈0，即向量落在切平面）");
    assert!(dot_pu.abs() < 1e-6);
    assert!(dot_pv.abs() < 1e-6);

    // 范数关系：Tu² = cos²v, Tv² = 1（单位球标准第一基本型）
    let norm_u2 = dot(&tu, &tu);
    let norm_v2 = dot(&tv, &tv);
    println!("|Tu|² = {norm_u2:.4} (理论 cos²v = {:.4}), |Tv|² = {norm_v2:.4} (理论 1)",
        v.cos().powi(2));
    assert!((norm_u2 - v.cos().powi(2)).abs() < 1e-6);
    assert!((norm_v2 - 1.0).abs() < 1e-6);

    // 切平面维数=2：Tu 与 Tv 线性无关（叉积非零）
    let cross = [
        tu[1] * tv[2] - tu[2] * tv[1],
        tu[2] * tv[0] - tu[0] * tv[2],
        tu[0] * tv[1] - tu[1] * tv[0],
    ];
    let cross_norm = (cross[0].powi(2) + cross[1].powi(2) + cross[2].powi(2)).sqrt();
    println!("切平面叉积范数 = {cross_norm:.4}（>0 即秩为 2）");
    assert!(cross_norm >= v.cos().abs() - 1e-6); // 北极 v=π/2 退化

    // ---- 环面参数化局部点与切向量（多面体网格预检）----
    let (rbig, r) = (3.0, 1.0);
    let q = torus_point(1.1, 0.4, r, rbig);
    println!("环面点 q = [{:.4}, {:.4}, {:.4}]", q[0], q[1], q[2]);
    // 采样 3600 个点，检查每个点与环面中心轴的距离关系：
    // sqrt(x²+y²) 应在 [rbig-r, rbig+r]
    let mut min_rad = f64::MAX;
    let mut max_rad = f64::MIN;
    for i in 0..60 {
        for j in 0..60 {
            let tt = i as f64 * std::f64::consts::TAU / 60.0;
            let vv = j as f64 * std::f64::consts::TAU / 60.0;
            let c = torus_point(tt, vv, r, rbig);
            let rad = (c[0].powi(2) + c[1].powi(2)).sqrt();
            min_rad = min_rad.min(rad);
            max_rad = max_rad.max(rad);
        }
    }
    println!("环面径向投影范围 [{min_rad:.4}, {max_rad:.4}]（理论 [{}, {}]）", rbig - r, rbig + r);
    assert!((min_rad - (rbig - r)).abs() < 0.11 && (max_rad - (rbig + r)).abs() < 0.11);

    // ---- 向量场作用（S² 旋转场，切向且不处处为零）----
    let p0 = sphere_point(0.3, 0.5);
    let field = [-p0[1], p0[0], 0.0]; // 绕 z 轴的旋转场
    let is_tangent = dot(&p0, &field);
    println!("旋转场与径向点积 = {is_tangent:.3e}");
    assert!(is_tangent.abs() < 1e-6);

    println!("✅ sphere_tangent 全部断言通过");
}