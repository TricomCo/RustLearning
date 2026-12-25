// 第36章 样例2：阻尼牛顿 + Armijo 线搜索（解决初值敏感）
use nalgebra::{DMatrix, DVector};

/// F(x) 目标（Rosenbrock 梯度向量，极小点在 (1,1)）
fn f_obj(x: &DVector<f64>) -> DVector<f64> {
    let (a, b) = (x[0], x[1]);
    DVector::from_vec(vec![
        -4.0 * a * (b - a * a) - 2.0 * (1.0 - a),
        2.0 * (b - a * a),
    ])
}

fn jac(x: &DVector<f64>) -> DMatrix<f64> {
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
}

/// Armijo 回溯线搜索：把目标范数当作下降度量
fn armijo_search(
    f: &dyn Fn(&DVector<f64>) -> DVector<f64>,
    x: &DVector<f64>,
    delta: &DVector<f64>,
    c: f64,
) -> f64 {
    let mut alpha = 1.0;
    let base = f(x).norm_squared();
    // 下降条件：||F(x+a·d)||^2 <= (1 - a) * ||F||^2 近似保证步长合理
    while f(&(x + alpha * delta)).norm_squared() >= (1.0 - c * alpha) * base && alpha > 1e-8 {
        alpha *= 0.5;
    }
    alpha
}

/// 阻尼牛顿：alpha 不恒定取 1，每次用线搜索找安全步长
fn damped_newton(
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
        let delta = j.lu().solve(&(-&fx)).unwrap_or_else(|| {
            // 奇异 Jacobian（或数值近奇异）：退回负梯度方向，保证至少不倒退
            -(&fx)
        }); // 牛顿方向
        let alpha = armijo_search(f, &x, &delta, 1e-4);
        x += alpha * delta;
    }
    x
}

fn main() {
    // 从"较远"的初值出发，普通牛顿容易发散的场景，阻尼牛顿也能收敛
    let starts = vec![
        DVector::from_vec(vec![0.0, 0.0]),
        DVector::from_vec(vec![-1.2, 1.0]),
        DVector::from_vec(vec![1.6, -0.3]),
    ];
    for s in starts {
        let x = damped_newton(&f_obj, &jac, s.clone(), 1e-8, 300);
        let err = f_obj(&x).norm();
        println!("初值 {s:?} -> 收敛点 ({:.6}, {:.6}), ||F||={err:.2e}", x[0], x[1]);
        // Rosenbrock 全局极小点 (1,1)，F=0
        assert!(err < 1e-5, "阻尼牛顿未收敛: {}", err);
        assert!((x[0] - 1.0).abs() < 1e-4 && (x[1] - 1.0).abs() < 1e-4);
    }

    // 打印线搜索实际采用的步长：远点处 α=1 大步前进，接近解后自然退缩避免越过极小点
    let mut x = DVector::from_vec(vec![-1.0, 0.5]);
    for _ in 0..10 {
        let fx = f_obj(&x);
        if fx.norm() < 1e-9 {
            break;
        }
        let delta = jac(&x).lu().solve(&(-fx)).unwrap();
        let alpha = armijo_search(&f_obj, &x, &delta, 1e-4);
        println!("步长 α = {alpha:.3}");
        x += alpha * delta;
    }
    println!("10 步后: ({:.6}, {:.6})", x[0], x[1]);

    println!("✅ damped_newton 全部断言通过");
}