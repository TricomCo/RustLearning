# 第 31 章 · 科学计算基石：ndarray 数值数组

> **本章目标**：掌握 Rust 科学计算的"短板补齐"神器——`ndarray` 多维数组库。它之于 Rust 相当于 numpy 之于 Python。
> 学完你将能：创建/操作 N 维数组；理解广播（Broadcasting）；完成数组级（向量化）运算；为论文级数值分析打下地基。

---

## 31.1 为什么科学计算必须要有 ndarray

原生 Rust 的数组（`[T; N]`）与 `Vec<T>` 是"扁平的"，做矩阵/张量运算极不顺手：

- 切片/视图/跨步迭代写到手抽筋
- `[二重循环]` 暴力求和，代码难看性能还不见得最优
- 没有广播、没有内建数学函数（如 exp/sin 作用于整个数组）

numpy 之于 Python 的每一件事，`ndarray` 在 Rust 里都给到了，还保持 Rust 的速度与所有权保证。

对照表：

| 能力 | Rust 原生 | Python numpy | **Rust ndarray** |
|------|-----------|--------------|------------------|
| N 维数组 | 手搓嵌套 Vec | `np.array` | `Array2<f64>` |
| 广播 | ❌ 无 | ✅ | ✅ |
| 切片视图 | ❌ | ✅ | ✅ |
| 向量化数学 | ❌ 手写循环 | ✅ | ✅ |
| 所有权/借用 | ✅ | 无概念 | ✅ |

---

## 31.2 依赖与基础类型

```toml
[dependencies]
ndarray = "0.17"
rand = "0.10"
```

类型体系（重点）：

| 类型 | 说明 | numpy 对应 |
|------|------|-----------|
| `Array1<T>` | 一维数组 | 1d array |
| `Array2<T>` | 二维数组（矩阵） | 2d array |
| `Array<T, IxN>` | 任意维 | ndarray |
| `ArrayView` | 只读视图（借用，不拷贝） | view |

---

## 31.3 创建数组

```rust
use ndarray::{array, Array, Array1, Array2, Axis};
use rand::RngExt;   // rand 0.10：random()/random_range() 都在 RngExt 上

// 直接用 array! 宏
let v: Array1<f64> = array![1.0, 2.0, 3.0];
let m: Array2<f64> = array![[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]];

// 全零/全一/等差数列/随机
let zeros = Array::<f64, _>::zeros((2, 3));
let ones  = Array::<f64, _>::ones((3,));
let linspace: Array1<f64> = Array::linspace(0.0, 1.0, 11);   // 0.0~1.0 均匀 11 点

// 从 Vec 构建
let data: Array1<i32> = Array::from(vec![1, 2, 3, 4, 5]);

// 随机（维度常用规则网格）
let mut rng = rand::rng();        // rand 0.10：thread_rng() 已删除
// 用 ndarray_rand 可更直接; 基础版手动填
let mut rnd = Array2::<f64>::zeros((3, 3));
for x in rnd.iter_mut() { *x = rng.random(); }   // 0.10：gen() 改名 random()（在 RngExt 上）
```

---

## 31.4 索引、切片与视图

```rust
use ndarray::{array, s, ArrayView1};

fn main() {
    let m = array![[1, 2, 3], [4, 5, 6], [7, 8, 9]];

    // 元素访问（返回 Copy 值）
    let e = m[[1, 2]];              // 6 （注意是 [[i,j]] 双括号）

    // 切片就是"视图"：只借用、不复制（零拷贝）
    let row: ArrayView1<i32> = m.slice(s![1, ..]);   // [4,5,6]
    let col: ArrayView1<i32> = m.slice(s![.., 1]);   // [2,5,8]
    let sub = m.slice(s![.., 1..3]);                  // 第 2、3 列
    let evens_idx = m.slice(s![.., ..;2]);            // 列步长 2：第 0、2 列

    println!("{e} {row} {col} {sub:?} {evens_idx:?}");
}
```

| 语法 | numpy | ndarray |
|------|-------|---------|
| 取元素得引用/副本 | `m[i,j]` | `m[[i,j]]` |
| 全范围 | `:` | `s![..]` |
| 区间 | `i:j` | `s![i..j]` |
| 步长 | `::k` | `s![..;k]` |

> 💡 视图（slice）是借用，零拷贝 O(1)——大量科学计算的热点在这儿：**对子矩阵做运算不需要复制数据**。

---

## 31.5 数组级运算（向量化）+ 广播

### 31.5.1 逐元素（Element-wise）

```rust
use ndarray::{array, Zip};   // array! 宏要从 crate 根导入；Zip 做逐元素

let a = array![1.0, 2.0, 3.0];
let b = array![4.0, 5.0, 6.0];

// 运算符重载
let c = &a + &b;      // [5,7,9]
let d = &a * 2.0;     // [2,4,6] 标量广播
let e = a.dot(&b);    // 点积 32.0 (1*4+2*5+3*6)

// 数学函数
let ex = a.mapv(f64::exp);       // 每个元素 exp
let ss = d.sum();                // 求和
let mn = a.mean().unwrap();      // 均值
```

### 31.5.2 广播（Broadcasting）

```rust
use ndarray::array;

// 一维往二维上"广播"
let mat = array![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
let bias = array![0.5, 0.5, 0.5];        // 每行都加上 bias
let biased = &mat + &bias;               // 自动广播（numpy 行为一致）
println!("{biased}");
```

| 运算 | 描述 | numpy 写法 | ndarray 写法 |
|------|------|-----------|--------------|
| `a.dot(&b)` | 矩阵点积 | `a @ b` | `a.dot(&b)` |
| `Zip::from(&a).and(&b).for_each` | 多数组逐元素遍历 | 常见于内积实现 | 惯用法 |
| `sum/mean/product` | 聚合 | `a.sum()` | 相同 |

---

## 31.6 实战：最小二乘线性回归（基础版）

用 ndarray 实现论文级回归第一步——ols：

```rust
use ndarray::{array, Array1, Array2};

/// 2x2 解析逆（ndarray 本身不提供矩阵求逆，小矩阵手写最省事）
fn invert2x2(a: &Array2<f64>) -> Option<Array2<f64>> {
    let det = a[[0, 0]] * a[[1, 1]] - a[[0, 1]] * a[[1, 0]];
    if det.abs() < 1e-12 { return None; }        // 奇异矩阵
    let inv_det = 1.0 / det;
    let mut out = Array2::zeros((2, 2));
    out[[0, 0]] =  a[[1, 1]] * inv_det;
    out[[0, 1]] = -a[[0, 1]] * inv_det;
    out[[1, 0]] = -a[[1, 0]] * inv_det;
    out[[1, 1]] =  a[[0, 0]] * inv_det;
    Some(out)
}

// Y = Xβ → β = (XᵀX)⁻¹ XᵀY
fn ols_estimate(x: &Array2<f64>, y: &Array1<f64>) -> Option<Array1<f64>> {
    let xt = x.t();                      // 转置（视图）
    let xtx = xt.dot(x);                 // XᵀX
    let inv = invert2x2(&xtx)?;          // ⚠️ 只对 2 列设计矩阵成立
    Some(inv.dot(&xt.dot(y)))
}

fn main() {
    // 数据点: y = 0.5 + 2.0 * t + 噪声
    let x = array![[1.0, 0.0], [1.0, 1.0], [1.0, 2.0], [1.0, 3.0], [1.0, 4.0]];
    let y = array![0.6, 2.7, 4.8, 6.6, 8.9];
    let beta = ols_estimate(&x, &y).expect("设计矩阵满秩");
    println!("截距={:.4} 斜率={:.4}", beta[0], beta[1]);   // ≈ 0.62 / 2.05
}
```

> ⚠️ 两个坑：① **ndarray 不内置矩阵求逆**——别指望 `solve_triangular` 能顶替（它要显式传 rhs 和 `UPLO`，且只解三角方程）；② 直接求逆只适合教学和小矩阵，真跑论文数据请用 **SVD/QR**（第 32 章 nalgebra 的 `.svd().solve()`）。此例重在练 ndarray 的转置/点积/视图集成。

---

## 31.7 遍历创新：Zip 让多数组并行操作更优雅

```rust
use ndarray::{array, Array1, Zip};

fn main() {
    let a = array![1.0, 2.0, 3.0];
    let b = array![10.0, 20.0, 30.0];
    let mut out = Array1::<f64>::zeros(3);

    // 三个数组按对应位置同时遍历（比两层循环表达力强）
    Zip::from(&mut out)
        .and(&a)
        .and(&b)
        .for_each(|o, &av, &bv| *o = av * bv + 1.0);

    println!("{out:?}");   // [11.0, 41.0, 91.0]
}
```

> Zip 的真相：它不只迭代,还能做到 "唯一所有权地逐元素写"——借用检查器能证明每个位置只写一次 → 后续配合 `rayon` 并行就在它外面包一层（第 33 章）。

---

## 🎯 本章实战 + 验收标准

**任务：数据预处理（论文常用套路）**

1. 生成 1000 个随机数（标准正态近似：12 个均匀数均值）。
2. 放进 `Array1<f64>`，计算 mean / std / min / max。
3. 做 z-score 标准化：`(x - mean) / std`。
4. 按照索引切片取前 100 个，保存为 CSV（手写格式即可）。

**验收标准**
1. 会用 `array!`、`zeros`、`linspace`、`from(Vec)`。
2. 用 `s![..]` 切片取行/列不拷贝。
3. 说清广播对"每行加 bias"的作用。
4. 能写出 `Zip` + 多数组逐元素处理。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘记取引用 | 运算把数组 move 走了 | `&a + &b` 借用, 保持 a/b 存活 |
| `a[[i,j]]` 写成 `a[i,j]` | 编译错误 | 双括号是 ndarray 惯用 |
| 形状不匹配 | 维度错误 panic | 先 `.shape()` 检查 |
| 求逆示意解法数值不稳 | 结果发散 | 换 SVD/QR（下章） |
| 切片+赋值想改原数组 | 要 mutable view | `m.slice_mut(s![...])` |

---

## 本章小结

- ndarray = Rust 的 numpy：N 维数组、切片视图、广播、向量化。
- 视图零拷贝（O(1) 借用）、`s![..]` 切片语法要熟。
- `&a + &b`、`.dot()`、`mapv`、`sum/mean` 处理日常数值计算。
- 下一步：线性代数利器 nalgebra 接管矩阵分解（第 32 章）。

**进阶阅读**
- ndarray 官方《Guide》
- ndarray 官方 `doc/ndarray_for_numpy_users.md`（仓库内自带 numpy 对照表）

---

## 📁 本章可运行样例索引（temple/ch31）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch31 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `array_create.rs` | ndarray 数组的创建与基本属性 | `cargo run -p ch31 --bin array_create` |
| `slice_view.rs` | 索引、切片与视图（零拷贝借用） | `cargo run -p ch31 --bin slice_view` |
| `broadcast_dot.rs` | 数组级运算、广播与点积 | `cargo run -p ch31 --bin broadcast_dot` |
| `ols_regression.rs` | 最小二乘线性回归（基础版） | `cargo run -p ch31 --bin ols_regression` |
| `preprocessing.rs` | 论文数据预处理套路（mean/std/min/max + z-score + CSV） | `cargo run -p ch31 --bin preprocessing` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`invert2x2()`, `ols_estimate_2d()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. 视图与拷贝切片有什么区别？（→31.4）
2. 广播解决了什么问题？（→31.5）
3. `a[[1,2]]` 与 numpy 的 `a[1,2]` 有何不同写法约定？（→31.4）
4. 为什么 OLS 最好用 SVD 而非直接求逆？（→31.6）