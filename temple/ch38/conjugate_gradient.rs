// 第38章 样例2：手写共轭梯度（CG）解大型三对角系统
use sprs::{CsMat, TriMat};

// 手写稀疏 matvec：y += A·x（沿 CSR 行遍历非零项，O(nnz)）
fn matvec_acc(a: &CsMat<f64>, x: &[f64], y: &mut [f64]) {
    for (i, row) in a.outer_iterator().enumerate() {
        let mut acc = 0.0;
        for (j, &v) in row.iter() {
            acc += v * x[j];
        }
        y[i] += acc;
    }
}

/// 共轭梯度：A 对称正定，b 任意右端，返回收敛解
fn cg(a: &CsMat<f64>, b: &[f64], tol: f64, max_iter: usize) -> Vec<f64> {
    let n = b.len();
    let mut x = vec![0.0; n];

    // r = b - A x（x0 = 0）
    let mut ax = vec![0.0; n];
    matvec_acc(a, &x, &mut ax);
    let mut r: Vec<f64> = b.iter().zip(&ax).map(|(&bi, &ai)| bi - ai).collect();
    let mut p = r.clone();
    let mut rho = r.iter().map(|v| v * v).sum::<f64>();

    for _ in 0..max_iter {
        if rho < tol * tol {
            break;
        }
        let mut ap = vec![0.0; n];
        matvec_acc(a, &p, &mut ap);
        let p_ap: f64 = p.iter().zip(&ap).map(|(&pi, &api)| pi * api).sum();
        let alpha = rho / p_ap;
        for i in 0..n {
            x[i] += alpha * p[i];
        }
        for i in 0..n {
            r[i] -= alpha * ap[i];
        }
        let rho_new = r.iter().map(|v| v * v).sum::<f64>();
        let beta = rho_new / rho;
        for i in 0..n {
            p[i] = r[i] + beta * p[i];
        }
        rho = rho_new;
    }
    x
}

fn main() {
    // 1D Poisson/振动离散三对角：[[3,-1,0],[-1,3,-1],[0,-1,3]]
    let n = 5;
    let mut tri = TriMat::new((n, n));
    for i in 0..n {
        tri.add_triplet(i, i, 3.0);
        if i > 0 {
            tri.add_triplet(i, i - 1, -1.0);
        }
        if i < n - 1 {
            tri.add_triplet(i, i + 1, -1.0);
        }
    }
    let a: CsMat<f64> = tri.to_csr();

    // 构造已知解 x* = [1,2,3,4,5]，算 b = A x*
    let x_star: Vec<f64> = (1..=n).map(|i| i as f64).collect();
    let mut b = vec![0.0; n];
    matvec_acc(&a, &x_star, &mut b);
    println!("右端 b = {b:?}");

    let x_sol = cg(&a, &b, 1e-10, 500);
    println!("CG 解 = {x_sol:?}");

    for (i, (&xi, &xs)) in x_sol.iter().zip(&x_star).enumerate() {
        assert!((xi - xs).abs() < 1e-6, "分量 {i} 偏差过大: {xi} vs {xs}");
    }

    // 大型化：n=2000 三对角仍然瞬解（稠密 would explode）
    let big_n = 2000;
    let mut tri2 = TriMat::new((big_n, big_n));
    for i in 0..big_n {
        tri2.add_triplet(i, i, 4.0);
        if i > 0 {
            tri2.add_triplet(i, i - 1, -1.0);
        }
        if i < big_n - 1 {
            tri2.add_triplet(i, i + 1, -1.0);
        }
    }
    let a2: CsMat<f64> = tri2.to_csr();
    let b2: Vec<f64> = (0..big_n).map(|i| if i % 10 == 0 { 1.0 } else { 0.0 }).collect();
    let x2 = cg(&a2, &b2, 1e-8, 300);
    println!("2000x2000 CG 完成，最终残差范数: {:.2e}", residual(&a2, &b2, &x2));
    assert!(residual(&a2, &b2, &x2) < 1e-5);

    println!("✅ conjugate_gradient 全部断言通过");
}

/// 计算 ||Ax - b||∞ 作为独立校验
fn residual(a: &CsMat<f64>, b: &[f64], x: &[f64]) -> f64 {
    let mut ax = vec![0.0; b.len()];
    matvec_acc(a, x, &mut ax);
    ax.iter()
        .zip(b)
        .map(|(&ai, &bi)| (ai - bi).abs())
        .fold(0.0f64, f64::max)
}