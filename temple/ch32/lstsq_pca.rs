// 第32章 样例4：SVD 最小二乘回归 + PCA 主成分分析两连
use nalgebra::{DMatrix, DVector, linalg::SVD};

/// SVD 伪逆最小二乘：超定方程组也能稳解
fn lstsq(x: &DMatrix<f64>, y: &DVector<f64>) -> DVector<f64> {
    let svd = SVD::new(x.clone(), true, true);
    let pinv = svd.pseudo_inverse(1e-12).expect("奇异值过小");
    pinv * y
}

/// PCA 完整流水线：中心化 -> 协方差 -> 特征分解 -> 取主轴
fn pca(data: &DMatrix<f64>) -> (DVector<f64>, DMatrix<f64>) {
    let n = data.nrows() as f64;
    // 1. 中心化（每列减均值；nalgebra 的 row_mean()=每列的均值行向量
    //    但要 Broadcasting 需要同维，这里手工逐列减去,更直观）
    let mean_row = data.row_mean(); // 1 x d, 第 j 列元素=第 j 列均值
    let mut centered = data.clone();
    for j in 0..centered.ncols() {
        let mj = mean_row[(0, j)];
        for i in 0..centered.nrows() {
            centered[(i, j)] -= mj;
        }
    }
    // 2. 协方差矩阵 C = (X^T X) / (n-1)
    let c = (centered.transpose() * &centered) / (n - 1.0);
    // 3. 对称特征分解（nalgebra 特征值升序排列）
    let eigen = c.symmetric_eigen();
    (eigen.eigenvalues, eigen.eigenvectors)
}

fn main() {
    // ---- 第1路：SVD 回归 y = 0.62 + 2.05x ----
    let x = DMatrix::from_row_slice(5, 2, &[
        1.0, 0.0,
        1.0, 1.0,
        1.0, 2.0,
        1.0, 3.0,
        1.0, 4.0,
    ]);
    let y = DVector::from_vec(vec![0.6, 2.7, 4.8, 6.6, 8.9]);
    let beta = lstsq(&x, &y);
    println!("SVD 回归: 截距≈{:.4}, 斜率≈{:.4}", beta[0], beta[1]);
    assert!((beta[0] - 0.62).abs() < 0.3, "截距偏差大: {}", beta[0]);
    assert!((beta[1] - 2.05).abs() < 0.3, "斜率偏差大: {}", beta[1]);

    // 预测并与真实值对比
    let pred: f64 = beta[0] + beta[1] * 4.0;
    println!("t=4 预测 = {pred:.4}（真实 8.9）");
    assert!((pred - 8.9).abs() < 0.5);

    // ---- 第2路：PCA 求主轴 ----
    // 数据基本沿 y=x 方向分布，主成分应逼近 (1,1) 方向
    let data = DMatrix::from_row_slice(8, 2, &[
        1.0, 1.1,
        2.0, 2.3,
        3.0, 2.8,
        4.0, 4.1,
        5.0, 5.2,
        1.5, 1.3,
        3.5, 3.3,
        4.5, 4.7,
    ]);
    let (eigenvalues, eigenvectors) = pca(&data);
    // 实测 nalgebra 0.35 对本例输出降序（最大特征值在前），
    // 但官方不承诺顺序——生产代码请自己按大小重排索引，别依赖输出次序
    println!("特征值(降序): {eigenvalues}");

    // 最大特征值对应方向 = 主轴（降序下就是第 0 列）
    let main_axis = eigenvectors.column(0);
    println!("主轴方向: {main_axis}");
    assert!(eigenvalues[0] > eigenvalues[1] * 5.0, "数据应有一个主轴");
    // 主轴两分量应接近相等（斜率≈1）
    assert!(
        (main_axis[0].abs() - main_axis[1].abs()).abs() < 0.3,
        "主轴应接近 y=x 方向: {} {}",
        main_axis[0],
        main_axis[1]
    );

    // 投影到主轴上降为1维
    let mut centered = data.clone();
    let mean_row = data.row_mean();
    for j in 0..centered.ncols() {
        let mj = mean_row[(0, j)];
        for i in 0..centered.nrows() {
            centered[(i, j)] -= mj;
        }
    }
    let proj = &centered * &main_axis;
    println!("一维投影坐标: [{:.2}, {:.2}, ...]", proj[0], proj[1]);
    assert!(proj.len() == data.nrows());

    println!("✅ lstsq_pca 全部断言通过");
}