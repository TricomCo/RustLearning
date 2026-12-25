# 第 32 章 · 线性代数实战：nalgebra

> **本章目标**：掌握 Rust 科学计算的核心库 `nalgebra`——矩阵运算、求解线性方程组、SVD/特征值分解、最小二乘。这些是 SCI 论文数学计算的"日常管家"。
> 学完你将能：用 nalgebra 解决矩阵分解、求解 Ax=b、PCA/回归等论文级数学问题。

---

## 32.1 nalgebra 是什么

`nalgebra` 是 Rust 最成熟的小型/中型线性代数库，覆盖：

- 矩阵/向量定义与运算（加乘、外积、点积）
- LU/QR/SVD/Cholesky/特征值分解
- 求解线性方程组 `Ax = b`
- 最小二乘（数据拟合、回归）
- 广泛应用于机器人、计算机视觉、科学计算

对照表：

| 能力 | numpy/scipy | Rust nalgebra |
|------|-------------|---------------|
| 矩阵类型 | `np.ndarray` | `DMatrix` / `SMatrix` |
| 求 `x = A⁻¹b` | `np.linalg.solve` | `a.lu().solve(&b)` |
| SVD | `np.linalg.svd` | `a.svd(true, true)` |
| 特征值 | `np.linalg.eigh` | `a.symmetric_eigen()` |
| 最小二乘 | `np.linalg.lstsq` | `a.svd` 或 `a.qr()` 解 |

---

## 32.2 依赖与动态/静态矩阵

```toml
[dependencies]
nalgebra = "0.35"
```

两种矩阵风格（选对你能少踩一半坑）：

| 类型 | 尺寸编译期已知？ | 内存 | 适用 |
|------|----------------|------|------|
| `SMatrix<f64, R, C>` | ✅ 静态 | 栈上 | 固定尺寸（如 3x3 旋转矩阵） |
| `DMatrix<f64>` | ❌ 动态 | 堆上 | 数据规模运行期才知（论文主流） |

```rust
use nalgebra::{DMatrix, DVector, Matrix3, Vector3};

fn main() {
    // 动态矩阵：用数据填 2x3（按行给 6 个数）
    let m = DMatrix::from_row_slice(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    println!("{m}");

    // 静态矩阵/向量：尺寸写在类型里
    let r: Matrix3<f64> = Matrix3::identity();   // 泛型要标注标量类型
    let v: Vector3<f64> = Vector3::new(1.0, 2.0, 3.0);
    println!("{} {v}", r[(0, 0)]);

    // 其他构建方式
    let z = DMatrix::<f64>::zeros(2, 3);
    let diag = DMatrix::<f64>::from_diagonal(&DVector::from_vec(vec![1.0, 2.0]));
    println!("{} {}", z.nrows(), diag[(1, 1)]);
}
```

---

## 32.3 矩阵基本运算

```rust
use nalgebra::DMatrix;

fn main() {
    let a = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    let b = DMatrix::from_row_slice(2, 2, &[5.0, 6.0, 7.0, 8.0]);

    let sum = &a + &b;
    let product = &a * &b;               // 矩阵乘法（内维要相等）
    let element = a.component_mul(&b);   // 逐元素乘（Hadamard）

    println!("{sum}\n{product}\n{element}");
    let a_t = a.transpose();             // 转置（返回视图）
    println!("{a_t}");

    // 行列式 / 迹
    let det = a.determinant();           // 1*4-2*3 = -2
    let tr = a.trace();                  // 1+4 = 5
    println!("det={det} tr={tr}");
}
```

---

## 32.4 解线性方程组 Ax = b（论文高频第一问）

```rust
use nalgebra::{DMatrix, DVector};

fn main() {
    // 2x2 方程组:
    // 1x + 2y = 3
    // 3x + 4y = 5   →  x = -1, y = 2
    let a = DMatrix::<f64>::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    let b = DVector::from_vec(vec![3.0, 5.0]);

    // ⚠️ DMatrix 本身没有 .solve()：必须先分解，再在分解结果上 solve
    match a.clone().lu().solve(&b) {
        Some(x) => {
            println!("解 x = {x}");                        // x = [-1, 2]
            assert!((x[0] + 1.0).abs() < 1e-9);
            assert!((x[1] - 2.0).abs() < 1e-9);
            assert!((&a * &x - &b).norm() < 1e-9);         // 回代验证 Ax == b
        }
        None => println!("矩阵奇异，无唯一解"),
    }
}
```

要点：
- **`DMatrix` 上没有 `solve` 方法**（直接写会编译报 E0599），正确写法是 `a.clone().lu().solve(&b)`：`lu()` 先做 LU 分解，`solve` 再解，O(n³) 常数小——`x = -1, y = 2` 正确。
- 固定尺寸矩阵（`SMatrix`）同样没有裸 `solve`，走 `a.lu().solve(&b)` 或 `a.qr().solve(&b)`。
- 返回 `Option`：奇异矩阵返回 None → **强制你处理病态问题**，不会静默给错答案。
- 多右端项：把分解结果存下来复用，别重复分解。
  ```rust
  let lu = a.lu();
  let x1 = lu.solve(&b1).unwrap();
  let x2 = lu.solve(&b2).unwrap();
  ```

---

## 32.5 特征值与奇异值分解（PCA 前一句话）

### 32.5.1 对称特征值分解

```rust
use nalgebra::DMatrix;

fn main() {
    let m = DMatrix::from_row_slice(3, 3, &[
        2.0, 1.0, 0.0,
        1.0, 2.0, 1.0,
        0.0, 1.0, 2.0,
    ]);
    let eigen = m.clone().symmetric_eigen();   // 对称矩阵 → 稳定、只需求一半
    println!("特征值: {}", eigen.eigenvalues);   // DVector
    println!("特征向量(按列): {}", eigen.eigenvectors);

    // ⚠️ 顺序别想当然：symmetric_eigen 不承诺排序，
    //    要"最大特征值+对应向量"就自己排序后再取
    let mut idx: Vec<usize> = (0..eigen.eigenvalues.len()).collect();
    // 闭包里必须给出 f64：nalgebra 的标量是泛型的，直接 .partial_cmp 会报 E0282
    idx.sort_by(|&i, &j| {
        let a: f64 = eigen.eigenvalues[i];
        let b: f64 = eigen.eigenvalues[j];
        b.partial_cmp(&a).unwrap()      // 降序
    });
    println!("最大特征值 {} 对应向量 {}", eigen.eigenvalues[idx[0]], eigen.eigenvectors.column(idx[0]));
}
```

### 32.5.2 通用 SVD（最稳,非方形也能用）

```rust
use nalgebra::DMatrix;

fn main() {
    let a = DMatrix::from_row_slice(3, 2, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]); // 3x2
    let svd = a.clone().svd(true, true);   // 两个 bool：是否算 U、是否算 Vᵀ
    let u = svd.u.as_ref().unwrap();       // m×m
    let s = &svd.singular_values;          // min(m,n) 个奇异值
    let v = svd.v_t.as_ref().unwrap().transpose();  // n×n

    println!("奇异值: {s:?}");
    println!("U {}x{}  V {}x{}", u.nrows(), u.ncols(), v.nrows(), v.ncols());
    // 自检：A = U Σ Vᵀ 重构回来应与 A 一致
    let mut sigma = DMatrix::zeros(u.ncols(), v.nrows());
    for i in 0..s.len() { sigma[(i, i)] = s[i]; }
    let recon = u * sigma * v.transpose();
    assert!((recon - a).norm() < 1e-9, "SVD 重构失败");
    println!("SVD 重构通过");
}
```

> SVD 为何是"最稳之神"：病态矩阵准奇异、任意矩形、求解最小二乘都用它；几乎不会发散。论文遇到"解不出来"先用 SVD 兜底。

---

## 32.6 最小二乘拟合两种做法

### 32.6.1 做法一：SVD 伪逆

```rust
use nalgebra::{DMatrix, DVector};

/// 手搓伪逆：pinv = V · Σ⁺ · Uᵀ（Σ⁺ 只对"非零"奇异值取倒数）
fn pseudo_inverse(a: &DMatrix<f64>) -> DMatrix<f64> {
    let svd = a.clone().svd(true, true);
    let u = svd.u.as_ref().expect("需要 U");
    let v_t = svd.v_t.as_ref().expect("需要 Vᵀ");
    let s = &svd.singular_values;

    let tol = 1e-12 * s.max();               // 阈值：比它小的奇异值当 0（数值秩）
    let mut s_inv = DMatrix::<f64>::zeros(v_t.nrows(), u.nrows());
    for i in 0..s.len() {
        if s[i] > tol { s_inv[(i, i)] = 1.0 / s[i]; }
    }
    v_t.transpose() * s_inv * u.transpose()
}

fn main() {
    // y = beta0 + beta1 * x 的设计矩阵（5×2，超定）
    let x = DMatrix::from_row_slice(5, 2, &[
        1.0, 0.0,
        1.0, 1.0,
        1.0, 2.0,
        1.0, 3.0,
        1.0, 4.0,
    ]);
    let y = DVector::from_vec(vec![0.6, 2.7, 4.8, 6.6, 8.9]);

    let beta = pseudo_inverse(&x) * &y;      // β = X⁺ y
    println!("截距={:.4} 斜率={:.4}", beta[0], beta[1]);   // ≈ 0.62 / 2.05
}
```

> 手搓伪逆的教学价值在于让你看清 SVD 三个因子各管什么；生产上线直接 `svd.pseudo_inverse(tol)`（下一节），一行顶这十行。

### 32.6.2 做法二：SVD solve 直接调用（推荐）

```rust
use nalgebra::{DMatrix, DVector, linalg::SVD};

fn lstsq(x: &DMatrix<f64>, y: &DVector<f64>) -> DVector<f64> {
    let svd = SVD::new(x.clone(), true, true);
    // 对超定方程组（行>列）用 SVD 解
    // 数值做法: x = pinv(y)  -> 直接:
    let pinv = svd.pseudo_inverse(1e-12).expect("奇异值过小");
    pinv * y
}

fn main() {
    let x = DMatrix::from_row_slice(5, 2, &[
        1.0, 0.0,
        1.0, 1.0,
        1.0, 2.0,
        1.0, 3.0,
        1.0, 4.0,
    ]);
    let y = DVector::from_vec(vec![0.6, 2.7, 4.8, 6.6, 8.9]);

    let beta = lstsq(&x, &y);
    println!("截距 ≈ {:.3}, 斜率 ≈ {:.3}", beta[0], beta[1]);  // ≈0.5, ≈2.0
}
```

> `SVD::pseudo_inverse(threshold)` 一行给你伪逆——最小二乘回归从此三五行完成，且数值稳定（第 31 章的"不稳"在这里被根治）。

---

## 32.7 主成分分析 PCA（降维四连）

```rust
use nalgebra::{DMatrix, DVector};

/// 返回 (投影矩阵 k×d, 降序排列的特征值)
fn pca(data: &DMatrix<f64>, k: usize) -> (DMatrix<f64>, DVector<f64>) {
    let n = data.nrows();
    let d = data.ncols();

    // 1. 中心化：row_mean() 给的是 1×d 的"每列均值"行向量。
    //    nalgebra 没有 numpy 那样的广播相减，老老实实逐列减。
    let mean_row = data.row_mean();          // 1×d
    let mut centered = data.clone();
    for j in 0..d {
        let mj = mean_row[(0, j)];
        for i in 0..n {
            centered[(i, j)] -= mj;
        }
    }

    // 2. 协方差矩阵 C = XᵀX/(n-1)  (d×d，与样本数无关)
    let c = (centered.transpose() * &centered) / (n as f64 - 1.0);

    // 3. 对称特征分解（只需 C 的一半，稳定）
    let eigen = c.symmetric_eigen();

    // 4. 自己排降序：symmetric_eigen 不承诺顺序
    let mut idx: Vec<usize> = (0..d).collect();
    // 闭包里必须给出 f64：nalgebra 的标量是泛型的，直接 .partial_cmp 会报 E0282
    idx.sort_by(|&i, &j| {
        let a: f64 = eigen.eigenvalues[i];
        let b: f64 = eigen.eigenvalues[j];
        b.partial_cmp(&a).unwrap()      // 降序
    });

    // 5. 取前 k 个特征向量拼成投影矩阵（每行一个主成分）
    let mut proj = DMatrix::<f64>::zeros(k, d);
    let mut vals = DVector::<f64>::zeros(k);
    for (r, &col) in idx.iter().take(k).enumerate() {
        vals[r] = eigen.eigenvalues[col];
        for j in 0..d {
            proj[(r, j)] = eigen.eigenvectors[(j, col)];
        }
    }
    (proj, vals)
}

fn main() {
    // 4 个样本、2 个特征；点大致沿 y≈x 排布
    let data = DMatrix::from_row_slice(4, 2, &[
        2.5, 2.4,
        0.5, 0.7,
        2.2, 2.9,
        1.9, 2.2,
    ]);
    let (proj, vals) = pca(&data, 2);
    println!("降序特征值: {vals}");
    assert!(vals[0] > vals[1], "第一主成分应解释更多方差");
    println!("第一主成分: {:?}", proj.row(0).iter().copied().collect::<Vec<_>>());

    // 降到 1 维：中心化后乘投影向量
    let mean_row = data.row_mean();
    let mut centered = data.clone();
    for j in 0..2 { for i in 0..4 { centered[(i, j)] -= mean_row[(0, j)]; } }
    let scores = &centered * proj.row(0).transpose();   // 4×1 得分
    println!("一维得分: {scores}");
}
```

> 💡 PCA 论文用例：把高维数据降到 k 维可视化、去相关、特征抽取。零件只有三个：中心化 → 协方差 `XᵀX/(n-1)` → 对称特征分解取前 k 个方向。

> 💡 PCA 论文用例：把高维数据降到 k 维可视化、去相关、特征抽取。核心 = 中心化 → 协方差 → 特征分解——你现在有了全部零件。

---

## 🎯 本章实战 + 验收标准

**任务：线性回归 + SVD 稳定性实验**

1. 构造 y = 3.0 + 1.5x + 噪声（5 个点）。
2. 用 SVD 伪逆做回归，验证截距≈3 斜率≈1.5。
3. 构造病态矩阵（接近奇异，如 [[1,1],[1,1+ε]]），分别用 `solve` 与 SVD 求 x，观察差异（SVD 更稳）。
4. 对 3 维数据集做 PCA 降到 2 维，打印投影坐标。

**验收标准**
1. 动态矩阵 `DMatrix` 构建与运算手法。
2. `solve` 的 Option 语义。
3. SVD vs 直接求逆的数值稳定性认知。
4. PCA 完整流水线（中心化→协方差→特征分解）。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 尺寸不匹配乘 | shape error | 检查 nrows/ncols |
| `.solve()` 返回 None | 奇异矩阵 | 换 SVD 或加正则化 λI |
| 特征值/奇异值顺序 | 与你预期不一致 | `symmetric_eigen` **不承诺排序**（实测 0.35 对本例是降序，但不能依赖）；自己按大小重排索引再取向量 |
| 用 `solve` 解超定 | 无解 | 最小二乘要 SVD（超定） |
| 忘记 `clone` | move 出错 | 中间矩阵多用 clone 保命 |

---

## 本章小结

- `DMatrix`(动态) 与 `SMatrix`(静态) 选择。
- `solve` 解 Ax=b、返回 Option 强制处理奇异。
- SVD：最稳的家庭万能工具（伪逆/最小二乘/降维）。
- PCA 流水线 = 中心化 + 协方差 + 特征分解（取前 k 个特征向量）三步完成。

**进阶阅读**
- nalgebra 官方文档与 examples
- 《Numerical Recipes》数值稳定性章节

---

## 📁 本章可运行样例索引（temple/ch32）

本章共 4 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch32 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `matrix_basics.rs` | 动态/静态矩阵构建与基本运算 | `cargo run -p ch32 --bin matrix_basics` |
| `solve_linear.rs` | 解线性方程组 Ax = b（论文高频第一问） | `cargo run -p ch32 --bin solve_linear` |
| `eigen_svd.rs` | 对称特征值 / SVD / 病态矩阵稳定性对比 | `cargo run -p ch32 --bin eigen_svd` |
| `lstsq_pca.rs` | SVD 最小二乘回归 + PCA 主成分分析两连 | `cargo run -p ch32 --bin lstsq_pca` |


## ✅ 本章自测

1. DMatrix 与 SMatrix 的选型依据？（→32.2）
2. `a.lu().solve(&b)` 为什么返回 Option？（→32.4）
3. SVD 相比 LU 在病态矩阵上的优势？（→32.5.2）
4. 写 PCA 三步流水线，并说明取"前 k 个"之前为什么要先排序。（→32.7）