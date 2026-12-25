// 第31章 样例3：数组级运算、广播与点积
use ndarray::{array, Array1, Zip};

fn main() {
    // 逐元素运算（运算符重载）
    let a: Array1<f64> = array![1.0, 2.0, 3.0];
    let b: Array1<f64> = array![4.0, 5.0, 6.0];
    let c = &a + &b; // [5,7,9]
    let d = &a * 2.0; // [2,4,6] 标量广播
    let dot: f64 = a.dot(&b); // 1*4+2*5+3*6 = 32
    println!("a+b = {c}");
    println!("a*2 = {d}");
    println!("a·b = {dot}");
    assert_eq!(c.to_vec(), vec![5.0, 7.0, 9.0]);
    assert_eq!(d.to_vec(), vec![2.0, 4.0, 6.0]);
    assert!((dot - 32.0).abs() < 1e-12);

    // 数学函数（向量化）：mapv 对全数组做逐元素函数
    let ex = a.mapv(f64::exp);
    let ss = d.sum();
    let mn = a.mean().unwrap();
    println!("exp(a) = {ex}");
    println!("sum(d) = {ss}, mean(a) = {mn}");
    assert!((ss - 12.0).abs() < 1e-12);
    assert!((mn - 2.0).abs() < 1e-12);
    assert!((ex[0] - f64::exp(1.0)).abs() < 1e-12);

    // 一维向二维广播：每行加同一个 bias
    let mat: ndarray::Array2<f64> = array![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
    let bias = array![0.5, 0.5, 0.5];
    let biased = &mat + &bias; // 每行都加上 bias（numpy 行为）
    println!("mat+bias = {biased}");
    assert_eq!(biased[[0, 0]], 1.5);
    assert_eq!(biased[[1, 2]], 6.5);

    // Zip 多数组逐元素遍历：out = a * b + 1
    let a1 = array![1.0, 2.0, 3.0];
    let b1 = array![10.0, 20.0, 30.0];
    let mut out = Array1::<f64>::zeros(3);
    Zip::from(&mut out)
        .and(&a1)
        .and(&b1)
        .for_each(|o, &av, &bv| *o = av * bv + 1.0);
    println!("Zip 结果 = {out:?}");
    assert_eq!(out.to_vec(), vec![11.0, 41.0, 91.0]);

    // 矩阵乘法：使用 dot 的 2D 版本
    let mat2: ndarray::Array2<f64> = array![[1.0, 2.0], [3.0, 4.0]];
    let vec = array![5.0, 6.0];
    let mv = mat2.dot(&vec); // [1*5+2*6, 3*5+4*6] = [17, 39]
    println!("mat·vec = {mv}");
    assert_eq!(mv.to_vec(), vec![17.0, 39.0]);

    // 减少操作沿轴：列均值
    use ndarray::Axis;
    let col_mean = mat.mean_axis(Axis(0)).unwrap();
    println!("列均值 = {col_mean}");
    let ref_col: f64 = col_mean[0];
    assert!((ref_col - 2.5).abs() < 1e-12, "列0均值 = (1+4)/2 = 2.5，得到 {ref_col}");

    println!("✅ broadcast_dot 全部断言通过");
}