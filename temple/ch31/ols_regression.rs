// 第31章 样例4：最小二乘线性回归（基础版）
// 数据: y ≈ 0.5 + 2.0*t，设计矩阵 X=[1 t]，求 beta = (X^T X)^-1 X^T y
// 这里用 2x2 解析逆实现（ndarray 不内置矩阵求逆；论文场景用第32章 nalgebra SVD）
use ndarray::{array, Array1, Array2};

/// 2x2 矩阵求逆（手动公式，简单教学专用）
fn invert2x2(a: &Array2<f64>) -> Option<Array2<f64>> {
    let det = a[[0, 0]] * a[[1, 1]] - a[[0, 1]] * a[[1, 0]];
    if det.abs() < 1e-12 {
        return None; // 奇异
    }
    let inv_det = 1.0 / det;
    let mut out = Array2::zeros((2, 2));
    out[[0, 0]] = a[[1, 1]] * inv_det;
    out[[0, 1]] = -a[[0, 1]] * inv_det;
    out[[1, 0]] = -a[[1, 0]] * inv_det;
    out[[1, 1]] = a[[0, 0]] * inv_det;
    Some(out)
}

/// 通用 OLS: beta = (X^T X)^-1 X^T y（用解析逆，仅适合小设计矩阵）
fn ols_estimate_2d(x: &Array2<f64>, y: &Array1<f64>) -> Option<Array1<f64>> {
    if x.ncols() != 2 {
        return None;
    }
    let xt = x.t();
    let xtx = xt.dot(x);
    let inv = invert2x2(&xtx)?;
    let xty = xt.dot(y);
    Some(inv.dot(&xty))
}

fn main() {
    // 数据点（文档原例）：近直线 y = 0.5 + 2.0*t
    let x = array![[1.0, 0.0], [1.0, 1.0], [1.0, 2.0], [1.0, 3.0], [1.0, 4.0]];
    let y = array![0.6, 2.7, 4.8, 6.6, 8.9];

    let beta = ols_estimate_2d(&x, &y).expect("设计矩阵应满秩");
    println!("截距 beta0 = {:.4}", beta[0]);
    println!("斜率 beta1 = {:.4}", beta[1]);

    // 文档真值：beta0 ≈ 0.62, beta1 ≈ 2.05
    assert!((beta[0] - 0.62).abs() < 0.15, "beta0 偏差过大: {}", beta[0]);
    assert!((beta[1] - 2.05).abs() < 0.15, "beta1 偏差过大: {}", beta[1]);

    // 用拟合结果预测 t=5 并给出残差平方和（RSS）
    let predict = |t: f64| beta[0] + beta[1] * t;
    let rss: f64 = x
        .rows()
        .into_iter()
        .zip(y.iter())
        .map(|(row, &yi)| {
            let t = row[1];
            let p = predict(t);
            (yi - p) * (yi - p)
        })
        .sum();
    println!("RSS = {rss:.4}（越小说明拟合越好）");

    assert!(rss < 1.0, "RSS 过大：{rss}");

    // 证明与解析逆互相自洽：moments (X^T X)^{-1}(X^T X) = I
    let xt = x.t();
    let xtx = xt.dot(&x);
    let inv = invert2x2(&xtx).unwrap();
    let id = inv.dot(&xtx);
    assert!((id[[0, 0]] - 1.0).abs() < 1e-10);
    assert!((id[[1, 1]] - 1.0).abs() < 1e-10);

    println!("✅ ols_regression 全部断言通过");
}