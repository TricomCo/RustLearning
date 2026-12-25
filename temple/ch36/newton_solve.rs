// 第36章 样例1：经典牛顿法解非线性方程组
use nalgebra::{DMatrix, DVector};

/// F(x) = [x1^2 + x2 - 3; x1 - x2^2 + 2]
fn f(x: &DVector<f64>) -> DVector<f64> {
    DVector::from_vec(vec![x[0] * x[0] + x[1] - 3.0, x[0] - x[1] * x[1] + 2.0])
}

/// 解析 Jacobian
fn jacobian(x: &DVector<f64>) -> DMatrix<f64> {
    DMatrix::from_row_slice(2, 2, &[2.0 * x[0], 1.0, 1.0, -2.0 * x[1]])
}

fn newton(
    f: &dyn Fn(&DVector<f64>) -> DVector<f64>,
    jac: &dyn Fn(&DVector<f64>) -> DMatrix<f64>,
    mut x: DVector<f64>,
    tol: f64,
    max_iter: usize,
) -> DVector<f64> {
    for _ in 0..max_iter {
        let fx = f(&x);
        if fx.norm() < tol {
            break;
        }
        let j = jac(&x);
        let delta = j.lu().solve(&(-&fx)).unwrap(); // 解 J·delta = -F
        x += delta;
    }
    x
}

fn main() {
    // 不同初值收敛到不同根，但都必须让 F(root)≈0
    let starts = vec![
        DVector::from_vec(vec![1.5, 1.5]),
        DVector::from_vec(vec![0.2, 0.4]),
        DVector::from_vec(vec![-1.0, 2.5]),
    ];
    for s in &starts {
        let root = newton(&f, &jacobian, s.clone(), 1e-10, 100);
        let resid = f(&root).norm();
        println!("初值 {s:?} -> 解 ({:.6}, {:.6}), ||F||={resid:.2e}", root[0], root[1]);
        assert!(resid < 1e-8, "牛顿法未收敛，残差 {resid}");
        // 手工验证把回代结果打印出来便于人工核对
        assert!(
            (root[0] * root[0] + root[1] - 3.0).abs() < 1e-6
                && (root[0] - root[1] * root[1] + 2.0).abs() < 1e-6
        );
    }

    // Rosenbrock：极小点在 (1,1)，其梯度=0，等价解非线性方程组
    let rosenb: &dyn Fn(&DVector<f64>) -> DVector<f64> = &|x: &DVector<f64>| {
        let (a, b) = (x[0], x[1]);
        DVector::from_vec(vec![
            -4.0 * a * (b - a * a) - 2.0 * (1.0 - a),
            2.0 * (b - a * a),
        ])
    };
    let rosenb_jac: &dyn Fn(&DVector<f64>) -> DMatrix<f64> = &|x: &DVector<f64>| {
        let (a, b) = (x[0], x[1]);
        DMatrix::from_row_slice(
            2,
            2,
            &[
                -4.0 * (b - a * a) + 8.0 * a * a + 2.0,
                -4.0 * a,
                -4.0 * a,
                2.0,
            ],
        )
    };
    let rb_root = newton(rosenb, rosenb_jac, DVector::from_vec(vec![0.2, 0.4]), 1e-10, 200);
    println!(
        "Rosenbrock 梯度零点: ({:.8}, {:.8}), ||F||={:.2e}",
        rb_root[0],
        rb_root[1],
        rosenb(&rb_root).norm()
    );
    assert!((rb_root[0] - 1.0).abs() < 1e-6);
    assert!((rb_root[1] - 1.0).abs() < 1e-6);

    println!("✅ newton_solve 全部断言通过");
}