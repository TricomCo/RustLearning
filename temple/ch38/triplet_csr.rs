// 第38章 样例1：TriMat(COO) 构建 -> CsMat(CSR) 转换与存储特性
use sprs::{CsMat, TriMat};

fn main() {
    // 1. 三元组构建（构建期用 COO：好写）
    let mut tri = TriMat::new((3, 2));
    tri.add_triplet(0, 0, 1.0);
    tri.add_triplet(0, 1, 2.0);
    tri.add_triplet(1, 0, 3.0);
    tri.add_triplet(2, 1, 5.0);
    let csr: CsMat<f64> = tri.to_csr();
    println!("csr = {csr:?}");
    assert_eq!(csr.nnz(), 4);
    assert_eq!(csr.shape(), (3, 2));

    // 2. 按 CSR 取非零元素（稀疏矩阵的本质：只存非零）
    for (row, s) in csr.outer_iterator().enumerate() {
        for (col, &v) in s.iter() {
            println!("a[{row}][{col}] = {v}");
        }
    }

    // 3. 稀疏乘法 & 转置
    let b = CsMat::new(
        (2, 3),
        vec![0, 2, 3],
        vec![0, 2, 1],
        vec![1.0, 2.0, 1.0],
    );
    let c = &csr * &b;
    println!("csr * b = {c:?}");
    assert_eq!(c.shape(), (3, 3));
    let at = csr.transpose_view().to_owned();
    println!("转置 = {at:?}");
    assert_eq!(at.shape(), (2, 3));

    // 4. 千维三对角稀疏矩阵：只存 3n-2 个非零
    let n = 1000;
    let mut tri2 = TriMat::new((n, n));
    for i in 0..n {
        tri2.add_triplet(i, i, 3.0);
        if i > 0 {
            tri2.add_triplet(i, i - 1, -1.0);
        }
        if i < n - 1 {
            tri2.add_triplet(i, i + 1, -1.0);
        }
    }
    let big: CsMat<f64> = tri2.to_csr();
    println!("1000x1000 三对角: nnz = {}", big.nnz());
    assert_eq!(big.nnz(), 3 * n - 2);
    // 稀疏存储才约 24KB，稠密要 8MB —— 这就是"规模=稀疏"的原因
    let bytes_sparse = big.nnz() * std::mem::size_of::<f64>();
    println!("稀疏存储 ~{bytes_sparse} 字节 vs 稠密 ~{n}x{n} 元素");

    println!("✅ triplet_csr 全部断言通过");
}

/// 帮助函数：构建 CsMat（row pointers / col indices / data 三数组）
#[allow(dead_code)]
fn csr_from_component(
    rows: usize,
    cols: usize,
    indptr: Vec<usize>,
    indices: Vec<usize>,
    data: Vec<f64>,
) -> CsMat<f64> {
    CsMat::new((rows, cols), indptr, indices, data)
}