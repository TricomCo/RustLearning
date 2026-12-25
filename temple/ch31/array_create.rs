// 第31章 样例1：ndarray 数组的创建与基本属性
use ndarray::{array, Array, Array1, Array2};

fn main() {
    // array! 宏直接创建字面量数组
    let v: Array1<f64> = array![1.0, 2.0, 3.0];
    let m: Array2<i32> = array![[1, 2], [3, 4], [5, 6]];
    println!("v = {v}, shape = {:?}", v.shape());
    println!("m = {m}");
    assert_eq!(v.len(), 3);
    assert_eq!(m.dim(), (3, 2));

    // 全零 / 全一 / 等差数列 / 从 Vec 构建
    let zeros = Array::<f64, _>::zeros((2, 3));
    let ones = Array::<i32, _>::ones(4);
    let linspace: Array1<f64> = Array::linspace(0.0, 1.0, 6);
    let from_vec: Array1<i32> = Array::from(vec![1, 2, 3, 4, 5]);
    println!("zeros = {zeros}");
    println!("ones = {ones}");
    println!("linspace = {linspace}");
    println!("from_vec = {from_vec}");

    assert_eq!(zeros.sum(), 0.0);
    assert_eq!(linspace.len(), 6);
    assert!((linspace[0] - 0.0).abs() < 1e-12);
    assert!((linspace[5] - 1.0).abs() < 1e-12);

    // 随机数填充（规则网格）
    // 注意：这里为了结果可复现，不使用线程随机，而是用确定性的伪随机公式
    let mut rnd = Array2::<f64>::zeros((3, 3));
    for (i, x) in rnd.iter_mut().enumerate() {
        // 确定性伪随机：确定性计算避免结果随机闪烁
        *x = (i * 37 % 101) as f64 / 101.0;
    }
    println!("rnd = {rnd}");
    assert_eq!(rnd.shape(), &[3, 3]);
    assert!(rnd.iter().all(|&x| (0.0..1.0).contains(&x)));

    // 属性：零维(标量) / 一维 / 二维
    let scalar = array![42.0];
    println!("scalar shape = {:?}（取元素用 scalar[0]）", scalar.shape());
    println!("v.ndim = {}  m.ndim = {}", v.ndim(), m.ndim());
    assert_eq!(v.ndim(), 1);
    assert_eq!(m.ndim(), 2);
    assert_eq!(scalar[0], 42.0);

    println!("✅ array_create 全部断言通过");
}