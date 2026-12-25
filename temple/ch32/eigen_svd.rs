// 第32章 样例3：对称特征值 / SVD / 病态矩阵稳定性对比
use nalgebra::DMatrix;

fn main() {
    // ---- 对称特征值分解 ----
    let m = DMatrix::<f64>::from_row_slice(3, 3, &[
        2.0, 1.0, 0.0,
        1.0, 2.0, 1.0,
        0.0, 1.0, 2.0,
    ]);
    let eigen = m.clone().symmetric_eigen();
    println!("特征值: {}", eigen.eigenvalues);
    println!("特征向量(列): {}", eigen.eigenvectors);

    // 特征值已知：3 阶对称阵特征值为 2+√2、2、2-√2
    // 注意：nalgebra 0.33 的 symmetric_eigen 按降序输出（最大在前）
    let lam = eigen.eigenvalues;
    let (a, b_, c) = (lam[0], lam[1], lam[2]);
    assert!((a - (2.0 + 2.0f64.sqrt())).abs() < 1e-9);
    assert!((b_ - 2.0).abs() < 1e-9);
    assert!((c - (2.0 - 2.0f64.sqrt())).abs() < 1e-9);

    // ---- 通用 SVD：最稳分解，矩形也能用 ----
    let a_mat = DMatrix::<f64>::from_row_slice(3, 2, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let svd = a_mat.clone().svd(true, true);
    let u = svd.u.clone().unwrap();
    let s = svd.singular_values.clone();
    let vt = svd.v_t.clone().unwrap(); // 已经是 V^T (2x2)
    println!("奇异值: {s}");
    // 重构 A = U[:, :2] * diag(s) * V^T
    let ut = u.columns(0, s.len()); // 3x2 截断
    let sil = DMatrix::<f64>::from_diagonal(&s);
    let recon = &ut * &sil * &vt;
    let recon_err = (recon - &a_mat).norm();
    println!("重构误差: {recon_err}");
    assert!(recon_err < 1e-10);

    // ---- 病态矩阵：near-singular 稳定性对比 ----
    // [[1,1],[1,1+ε]] 条件数 ~ 2/ε；RHS 相差仅 1e-8 却给出完全不同的解
    let eps = 1e-8;
    let ill = DMatrix::<f64>::from_row_slice(2, 2, &[1.0, 1.0, 1.0, 1.0 + eps]);
    // b1 = [2, 2+ε] 对应真解 [1,1]; b2 = b1 + [0, 1e-8] 剧烈改变解
    let b1 = nalgebra::DVector::from_vec(vec![2.0, 2.0 + eps]);
    let b2 = nalgebra::DVector::from_vec(vec![2.0, 2.0 + eps + 1e-8]);
    let truth = nalgebra::DVector::from_vec(vec![1.0, 1.0]);
    let x_lu_1 = ill.clone().lu().solve(&b1).expect("b1 可解");
    let x_lu_2 = ill.clone().lu().solve(&b2).expect("b2 可解");
    println!("LU  解 b1: {:?}", x_lu_1.as_slice());
    println!("LU  解 b2: {:?}（应远离真解，多数值放大）", x_lu_2.as_slice());
    let err_lu_1 = (&x_lu_1 - &truth).norm();
    let jump_lu = (&x_lu_2 - &truth).norm();
    println!("LU b1 误差={err_lu_1:.3e}  LU b2 误差={jump_lu:.3e}");
    assert!(err_lu_1 < 1e-3, "精确 RHS 下 LU 应能解出真解");
    assert!(jump_lu > 0.5, "病态矩阵应将微小 RHS 扰动放大成大误差");

    // SVD 截断小奇异值后对扰动不敏感：b2 下的 SVD 解仍贴近真解
    let svd_ill = ill.clone().svd(true, true);
    // rcond 高于第二奇异值(≈ε/2) → 视其为零频，截断后为最小二乘稳定解
    let x_svd_2 = svd_ill.pseudo_inverse(1e-6).unwrap() * b2.clone();
    println!("SVD 解 b2（截断 σ<1e-6）: {:?}", x_svd_2.as_slice());
    let err_svd_2 = (&x_svd_2 - &truth).norm();
    println!("SVD b2 误差={err_svd_2:.3e}");
    assert!(err_svd_2 < 0.3, "SVD 截断应给出稳定解，得到 {err_svd_2:.3}");
    assert!(err_svd_2 < jump_lu, "SVD 应显著优于 LU 的病态结果");

    println!("✅ eigen_svd 全部断言通过");
}