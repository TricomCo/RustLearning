// 第32章 样例1：动态/静态矩阵构建与基本运算
use nalgebra::{DMatrix, DVector, Matrix3, Vector3};

fn main() {
    // 动态矩阵：运行期才知道尺寸，论文主流
    let a = DMatrix::<f64>::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    let b = DMatrix::<f64>::from_row_slice(2, 2, &[5.0, 6.0, 7.0, 8.0]);
    let sum = &a + &b;
    let product = &a * &b;
    let elementwise = a.component_mul(&b);
    let a_t = a.transpose();
    let det = a.determinant();
    let tr = a.trace();
    println!("a = {a}");
    println!("a+b = {sum}");
    println!("a*b = {product}");
    println!("Hadamard = {elementwise}");
    println!("det = {det}, tr = {tr}");
    assert_eq!(sum[(0, 0)], 6.0);
    assert_eq!(product[(0, 0)], 19.0);
    assert_eq!(elementwise[(1, 1)], 32.0);
    assert_eq!(a_t[(0, 1)], 3.0);
    assert!((det + 2.0).abs() < 1e-12); // 1*4 - 2*3 = -2
    assert!((tr - 5.0).abs() < 1e-12);

    // 静态矩阵：尺寸编译期已知，栈上分配
    let r = Matrix3::identity();
    let v = Vector3::new(1.0, 2.0, 3.0);
    let applied = r * v;
    println!("I * v = {applied}");
    assert_eq!(applied, v);

    // 其他构建方式
    let z = DMatrix::<f64>::zeros(2, 3);
    let diag = DMatrix::<f64>::from_diagonal(&DVector::from_vec(vec![1.0, 2.0]));
    println!("zeros = {z}");
    println!("diag = {diag}");
    assert_eq!(z.shape(), (2, 3));
    assert_eq!(diag[(1, 1)], 2.0);

    // 矩阵乘法尺寸不符会在运行期 panic —— 用断言心理建设，不真跑
    assert_eq!(a.nrows(), a.ncols());
    println!("✅ matrix_basics 全部断言通过");
}