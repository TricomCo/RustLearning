// 第32章 样例2：解线性方程组 Ax = b（论文高频第一问）
use nalgebra::{DMatrix, DVector};

fn main() {
    // 2x2 方程组:
    // 1x + 2y = 3
    // 3x + 4y = 5   -> x = -1, y = 2
    let a = DMatrix::<f64>::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    let b = DVector::from_vec(vec![3.0, 5.0]);

    match a.clone().lu().solve(&b) {
        Some(x) => {
            println!("解 x = {x}");
            assert!((x[0] + 1.0).abs() < 1e-9, "x0 应为 -1，得到 {}", x[0]);
            assert!((x[1] - 2.0).abs() < 1e-9, "x1 应为 2，得到 {}", x[1]);
            // 回代验证 A*x == b
            let check = &a * &x;
            assert!((check[0] - 3.0).abs() < 1e-9);
            assert!((check[1] - 5.0).abs() < 1e-9);
        }
        None => panic!("矩阵奇异不应发生在满秩情形"),
    }

    // 奇异矩阵：solve 返回 None，强制你处理病态问题
    let singular = DMatrix::<f64>::from_row_slice(2, 2, &[1.0, 2.0, 2.0, 4.0]);
    match singular.clone().lu().solve(&b) {
        Some(_) => panic!("奇异矩阵不应有解"),
        None => println!("奇异矩阵 → solve 返回 None（数值上 det=0）"),
    }
    assert!((singular.determinant()).abs() < 1e-12);

    // 多右端项：重复 solve 即可（另有更高效的 LU 分解复用）
    let b2 = DVector::from_vec(vec![7.0, 8.0]);
    let x2 = a.lu().solve(&b2).expect("A 满秩");
    assert!((x2[0] + 6.0).abs() < 1e-9); // x = -6,  y = 6.5
    assert!((x2[1] - 6.5).abs() < 1e-9);

    println!("✅ solve_linear 全部断言通过");
}