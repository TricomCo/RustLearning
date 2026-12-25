// 第31章 样例2：索引、切片与视图（零拷贝借用）
use ndarray::{array, s};

fn main() {
    let m = array![[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    assert_eq!(m.dim(), (3, 3));

    // 元素访问：注意是双括号 [[i, j]]
    let e = m[[1, 2]]; // 第2行第3列 = 6
    println!("m[[1,2]] = {e}");
    assert_eq!(e, 6);

    // 切片视图（借用，不拷贝）
    let row = m.slice(s![1, ..]); // 第 2 行 [4,5,6]
    let col = m.slice(s![.., 1]); // 第 2 列 [2,5,8]
    let sub = m.slice(s![.., 1..3]); // 所有行、第 2~3 列
    let evens_cols = m.slice(s![.., ..;2]); // 所有行、隔列取
    println!("row = {row}");
    println!("col = {col}");
    println!("sub = {sub}");
    println!("evens_cols = {evens_cols}");

    assert_eq!(row.to_vec(), vec![4, 5, 6]);
    assert_eq!(col.to_vec(), vec![2, 5, 8]);
    assert_eq!(sub[[0, 0]], 2);
    assert_eq!(evens_cols[[2, 0]], 7);

    // 视图是借用：对视图做运算定义在视图上，不影响原数组
    let doubled_row: ndarray::Array1<i32> = &row * 2;
    println!("row*2 = {doubled_row}");
    assert_eq!(doubled_row.to_vec(), vec![8, 10, 12]);
    // 原数组没变
    assert_eq!(m[[1, 0]], 4);

    // 步长切片取对角线入技巧：s![..;2] 每隔一行
    let big = array![[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15]];
    let strided = big.slice(s![..;2, 1..3]);
    println!("big 行列步长切片 = {strided}");
    assert_eq!(strided.shape(), &[2, 2]);
    assert_eq!(strided[[0, 0]], 1);
    assert_eq!(strided[[1, 1]], 10);

    // fold 也能对视图求和（聚合）
    let total: i32 = row.iter().sum();
    let row_norm: i32 = row.iter().map(|x| x * x).sum();
    println!("row sum = {total}, row 平方和 = {row_norm}");
    assert_eq!(total, 15);
    assert_eq!(row_norm, 77);

    println!("✅ slice_view 全部断言通过");
}