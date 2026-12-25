# 第 35 章 · 统计、FFI 与 Python 互操作

> **本章目标**：补齐科学计算末段拼图——统计检验（statrs）、调用 C/C++ 数值库（FFI）、与 Python 生态双向互调（PyO3）。
> 学完你将能：做 t 检验/卡方检验；在 Rust 里调用 BLAS/LAPACK 级高性能库；把一个数学函数打包给你 Python 同事直接 import。

---

## 35.1 三种"向外借力"的场景

| 场景 | 工具 | 解决什么 |
|------|------|---------|
| 概率分布与统计检验 | `statrs` | 区间估计、假设检验、RNG 分布 |
| 调用 C/C++ 高性能库 | FFI（extern "C"） | BLAS/LAPACK/GSL 等工业级内核 |
| 和 Python 生态互通 | `PyO3` | numpy/pandas/scipy 里的算法直接用，或把 Rust 做成 Python 模块 |

> 论文的工作流往往是：数据在 Python/numpy → 核心重算点下放 Rust（安全+快）→ 结果再回 Python 画图/分析。PyO3 就是这座桥。

---

## 35.2 statrs：统计分布与检验

```toml
[dependencies]
statrs = "0.19"
rand = "0.10"
```

> 📌 版本以 `temple/ch35/Cargo.toml` 为准（这是实际跑通的那一份）。本章样例已升级到 statrs 0.19 + rand 0.10 并全绿；注意 rand 0.10 把 `distributions` 模块改名为 `distr`，`thread_rng()` 删除（用 `rand::rng()`）。以后升级同样要重跑 `temple\test_all.ps1` 再落文档。

```rust
use statrs::distribution::{Normal, ContinuousCDF};

fn main() {
    // 1. 正态分布
    let n = Normal::new(0.0, 1.0).unwrap();       // N(0,1)
    let z = n.cdf(1.96);                          // Φ(1.96) ≈ 0.975
    println!("P(Z ≤ 1.96) = {z:.4}");

    // 2. 求分位数（临界值）
    let crit = n.inverse_cdf(0.975);              // ≈ 1.96
    println!("z(0.975) = {crit:.4}");

    // 3. 生成随机样本
    use rand::distr::Distribution;   // rand 0.10：模块 distributions → distr
    let mut rng = rand::rng();       // rand 0.10：thread_rng() 已删除
    let sample: Vec<f64> = (0..10).map(|_| n.sample(&mut rng)).collect();
    println!("样本: {sample:?}");
}
```

其他常用分布：`StudentsT`（t 分布，算置信区间）、`ChiSquared`（卡方检验）、`Binomial`、`Poisson`、`Uniform`。

```rust
use statrs::distribution::{StudentsT, ContinuousCDF};

fn main() {
    // t 分布的构造是三元组：StudentsT::new(位置, 尺度, 自由度)
    // 注意不是 T / TDistribution —— statrs 0.19 里没有这两个名字（实测报 no `T` in `distribution`）
    let t = StudentsT::new(0.0, 1.0, 5.0).unwrap();  // 标准 t，df = 5
    println!("P(t ≤ 2.015) ≈ {:.4}", t.cdf(2.015));  // 查表值 df=5 时约 0.95

    // 双侧 p 值常用写法：p = 2 * (1 - CDF(|t|))
    println!("双侧 p(2.015) ≈ {:.4}", 2.0 * (1.0 - t.cdf(2.015)));
}
```

---

## 35.3 FFI：调用 C 数值库（以 libm 为例）

Rust 可以直接链接 C ABI。标准 C 数学库里不少函数（如 `erf` 误差函数、`lgamma` 对数 Γ 函数）原生没有，通过 FFI 一行调入。

**示例：extern 引入 C 的 erf（误差函数）**

```rust
// 声明 C 库函数（一般是 -lm）
unsafe extern "C" {
    fn erf(x: f64) -> f64;
    fn lgamma(x: f64) -> f64;
    fn hypot(x: f64, y: f64) -> f64;
}

fn main() {
    unsafe {
        println!("erf(1.0) = {}", erf(1.0));        // ≈ 0.8427
        println!("lgamma(5) = {}", lgamma(5.0));      // ≈ ln(24)
        println!("hypot(3,4) = {}", hypot(3.0, 4.0)); // 5.0
    }
}
```

要点：
- `extern "C"` 声明的是**不安全的 FFI**，调用必须包在 `unsafe {}`；Rust 2024 起块本身也要写 `unsafe extern "C"`。
- 真正"std 没有"的是 `erf`/`lgamma` 这类（`hypot` 其实 std 有：`f64::hypot(y)`，别重复造）。
- 链接方式：
  - Linux/glibc：libm 通常要显式链 `-lm` → 项目根建 `build.rs` 写 `println!("cargo:rustc-link-lib=m");`，或给声明加 `#[link(name = "m")]`。
  - Windows MSVC：`erf`/`lgamma`/`hypot` 都在 UCrt 里，**不用额外链接**，上面那个例子在 Windows 上直接能跑。
  - 跨平台最省心：用 `libm` crate（纯 Rust 实现同一批函数，零链接）。
- **推荐做法**：缺的数学函数先去 crate 找——`libm`、`statrs` 内部都实现了，别轻易裸 FFI。真正值得 FFI 的是 BLAS/LAPACK/Netlib 这种"几十年优化 + 没法重写"的内核。

---

## 35.4 PyO3：把 Rust 函数变成 Python 模块

场景：你写好的回归/矩阵算法，不想在 Python 里重写一遍慢的，直接做成 `pip install` 的加速包。

```toml
[package]
name = "mysci"
version = "0.1.0"

[lib]
crate-type = ["cdylib"]

[dependencies]
pyo3 = { version = "0.30", features = ["extension-module"] }   # 2026-12 最新 0.30.1
ndarray = "0.17"
```

`src/lib.rs`：

```rust
// ⚠️ 需 `pyo3` 依赖 + `crate-type = ["cdylib"]`，且要在 Python 环境里 import，不能按普通 bin 编译。
use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;

/// 在 Python 里调用: import mysci; mysci.gauss(x, mu, sigma)
#[pyfunction]
fn gauss(x: f64, mu: f64, sigma: f64) -> f64 {
    const SQRT_2PI: f64 = 2.5066282746310002;
    let z = (x - mu) / sigma;
    (-0.5 * z * z).exp() / (sigma * SQRT_2PI)
}

#[pymodule]
fn mysci(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(gauss, m)?)?;
    Ok(())
}
```

构建与使用：

```bash
# 用 maturin 构建（PyO3 标准流程）
pip install maturin
maturin develop            # 直接装进当前虚拟环境
python -c "import mysci; print(mysci.gauss(0.0,0.0,1.0))"
```

> 💡 PyO3 也支持**反向**：在 Rust 里 `pyo3::Python::with_gil` 调用 Python/numpy。论文里最常见的其实是正向——把热区下沉到 Rust。
>
> ⚠️ **样例状态**：PyO3 这条链需要本机 Python 环境 + maturin，未纳入 `temple/ch35` 的样例（该章只有 `stat_distributions` 与 `c_ffi_sim` 两个，都已在工作区内跑通）。`Bound` API 自 0.21 定型，上面 `&Bound<PyModule>` 的写法在 0.21～0.30 都成立；再往上仍要照 changelog 核对。

---

## 35.5 BLAS/LAPACK 高性能线性代数接入展望

真大规模矩阵（万×万）建议：

- **`nalgebra` 走的是纯 Rust 路线，不接 BLAS**——它没有 `blas` feature，算法自己实现（对中小矩阵足够，万级就要换）。这点别搞错，网上不少说法是错的。
- 要 BLAS/LAPACK：`ndarray-linalg`（绑定 LAPACK）+ OpenBLAS / Intel MKL；纯 Rust 的高性能替代是 `faer`（无需系统库，2026 年已是成熟选项）。
- 连接方式：`ndarray-linalg` 用 feature 选择后端（`openblas-system` 用系统库、`openblas-static` 自带编译、`intel-mkl-*` 用 MKL），LAPACK 由后端 crate 提供。

```toml
ndarray-linalg = { version = "0.18", features = ["openblas-system"] }
# 前提：本机已装 OpenBLAS（Windows 可用 vcpkg 装，或改 openblas-static 让它自己编）
# 版本必须与 ndarray 大版本对齐：ndarray-linalg 0.18 ↔ ndarray 0.17
```

> 核心认知：**数学内核成熟**（BLAS 有几十年优化），我们该做的是"接上"而不是"重造"。Rust 作为胶水层负责安全与并行，内核交给成熟的数值库——这是论文级性能的正道。

> 核心认知：**数学内核成熟**（BLAS 有几十年优化），我们该做的是"接上"而不是"重造"。Rust 作为胶水层负责安全与并行，内核交给 C 库——这是论文级性能的正道。

---

## 🎯 本章实战 + 验收标准

**任务：分组数据 t 检验（statrs）**

1. 生成两组正态样本（如 N(0,1) vs N(0.3,1)，各 100 点）。
2. 计算均值差、合并方差、t 统计量。
3. 查 t 分布 CDF 得到 p 值。
4. 判断 0.05 水平是否显著。

**扩展任务**
1. 用 FFI 调 C `erf`，验证与 `statrs` 正态 CDF 一致性。
2. 用 maturin + PyO3 把一个"数组求和"函数做成 Python 模块并对比速度。
3. 尝试 read/write numpy `.npy` 文件（可用 `npyz` crate），打通数据链路。

**验收标准**
1. statrs 分布/检验 API（cdf/inverse_cdf/sample）。
2. FFI 的 `extern "C"` + `unsafe` 写法与陷阱。
3. PyO3 基本流程（cdylib + pyfunction + pymodule + maturin）。
4. 明白"内核外包给 BLAS"的演进路线。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| FFI 忘写 unsafe | 编译报错 | FFI 是 unsafe 的；封装成 safe 函数 |
| PyO3 编不过 | 找不到 lib | crate-type 必须 cdylib + extension-module |
| maturin 版本不匹配 | build 失败 | 对齐 pyo3/maturin 大版本 |
| statrs 参数错误 | unwrap panic | 分布参数有约束（如 σ>0）用 unwrap 前检查 |
| 混淆正态/卡方查表 | 结果差一个平方 | 分布与检验族要选对 |

---

## 本章小结

- `statrs`：概率分布、临界值、随机样本、假设检验一脚踢。
- FFI：`extern "C"` 调历史 C 库，但能在 crate 里解决的优先 crate。
- PyO3 + maturin：热区 Rust→Python 模块；也可反向调 Python。
- BLAS/LAPACK：百万级矩阵的正规解法，rust 只做胶水。
- 至此科学计算五大件齐活：ndarray（数组）→ nalgebra（线代）→ rayon（并行）→ plotters（作图）→ statrs/FFI/PyO3（统计与互操作）。

**进阶阅读**
- statrs 官方文档
- PyO3 用户指南
- ndarray-linalg 文档（BLAS/LAPACK）

---

## 📁 本章可运行样例索引（temple/ch35）

本章共 2 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch35 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `stat_distributions.rs` | statrs 统计分布工具箱（PDF/CDF/矩/采样） | `cargo run -p ch35 --bin stat_distributions` |
| `c_ffi_sim.rs` | C ABI 编程（ffi 机制模拟） | `cargo run -p ch35 --bin c_ffi_sim` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`c_norm()`, `c_normalize_inplace()`, `c_scale()`
- 结构体：`CPoint`
- 枚举：—
- trait：—


## ✅ 本章自测

1. statrs 怎么算 t 检验的 p 值？（→35.2）
2. FFI 为什么必须是 unsafe？（→35.3）
3. PyO3 包的构建流程？（→35.4）
4. 什么时候值得接 BLAS？（→35.5）