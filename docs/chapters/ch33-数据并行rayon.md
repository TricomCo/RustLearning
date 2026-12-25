# 第 33 章 · 数据并行提速：rayon

> **本章目标**：掌握 Rust 最易用的并行武器 `rayon`——把串行迭代器改成并行，一行代码吃满多核。
> 学完你将能：用 `par_iter` 并行处理大型数据；编写蒙特卡洛模拟并提速；理解并行安全（Send/Sync）在 rayon 里的自动保证。

---

## 33.1 为什么论文计算需要并行

数值计算一旦数据规模上来（比如蒙特卡洛 10^8 次采样、大规模网格求解），**串行会变成性能瓶颈**——而你的 CPU 明明有 8 核闲着。

| 语言 | 并行写法难度 |
|------|-------------|
| Python | numpy 向量化（受限于 GIL 多线程）或 multiprocessing（重） |
| C/C++ | OpenMP pragma 或手写 pthread（易错） |
| Rust | **rayon：一行 `.par_iter()`，编译器保证线程安全** |

rayon 的价值：
1. **零心智负担**：把 `.iter()` 改成 `.par_iter()` 就行
2. **自动负载均衡**：任务池动态调度，不手写分块
3. **安全的自动**：借用检查器保证你传进 worker 的数据不会数据竞争

---

## 33.2 依赖与 .par_iter()

```toml
[dependencies]
rayon = "1.12"
rand = "0.10"     # 样例中生成随机数据用
```

先看对照：

```rust
use rayon::prelude::*;

fn main() {
    let data: Vec<i64> = (1..=1_000_000).collect();

    // 串行
    let total: i64 = data.iter().sum();
    // 并行（只改这一处）
    let total_par: i64 = data.par_iter().sum();

    assert_eq!(total, total_par);
    println!("{total}");
}
```

### 33.2.1 三大入口

| 方法 | 池 | 对应串行 | 用途 |
|------|-----|---------|------|
| `par_iter()` | 全局线程池 | `.iter()` | 遍历借用（`&T`） |
| `par_iter_mut()` | 全局 | `.iter_mut()` | 遍历可变借用 |
| `into_par_iter()` | 消费 | `.into_iter()` | 消费容器 |

```rust
use rayon::prelude::*;

fn main() {
    let v: Vec<i64> = (1..=100_000).collect();

    // 1. par_iter 求和（数据是共享借用）
    let sum: i64 = v.par_iter().sum();
    println!("sum = {sum}");

    // 2. map + collect
    let doubled: Vec<i64> = v.par_iter().map(|&x| x * 2).collect();

    // 3. filter + sum
    let even_sum: i64 = v.par_iter().filter(|&&x| x % 2 == 0).sum();

    // 4. 可变：每个元素原地乘 3
    let mut v2 = vec![1, 2, 3, 4];
    v2.par_iter_mut().for_each(|x| *x *= 3);
    println!("{v2:?}");
}
```

> 💡 关键区别只是迭代器 trait 不同：rayon 用 `ParallelIterator`。凡是 `.sum()/.map()/.filter()/.fold()/.collect()` 都能并行化，接口和串行逐一对上。

---

## 33.3 蒙特卡洛模拟：并行采样

### 33.3.1 问题：估算圆周率 π

投随机点到单位方形，统计落在单位圆内的比例：

```rust
use rayon::prelude::*;

fn main() {
    let samples = 10_000_000u64;

    // rayon 把 range 自动切块；每块在自己的 worker 线程上跑
    let inside = (0..samples)
        .into_par_iter()
        .map(|_| {
            // rand::random() 用的是**线程本地** RNG（等价 rand::rng().random()），
            // 无跨线程共享状态、无锁，正是并行采样要的
            let x: f64 = rand::random();
            let y: f64 = rand::random();
            if x * x + y * y <= 1.0 { 1u64 } else { 0 }
        })
        .sum::<u64>();

    let pi = 4.0 * inside as f64 / samples as f64;
    println!("π ≈ {pi}");
}
```

- `(0..samples).into_par_iter()` 让 rayon 自动把 range 分割到多核。
- `rand::random()` 每次取线程本地 RNG，**不存在线程间共享随机状态**（闭包要能 `move` 到 worker 线程，所以捕获物必须 Send；线程本地 RNG 天然满足）。要自己的 RNG 实例就用 `rand::rng()`，注意 `random()/random_range()` 方法来自 trait **`rand::RngExt`**（rand 0.10 拆出来的，`thread_rng()` 已删除）。

### 33.3.2 更稳做法：并行 fold（每个分区聚合）

```rust
use rayon::prelude::*;

// 并行 reduce：每个分区先自己求部分和，再合并
fn parallel_sum(data: &[f64]) -> f64 {
    data.par_iter().fold(|| 0.0, |acc, &x| acc + x).sum()
}
```

> `fold(identity, op)` 每块独立跑，最后自动合并——标准的分治汇总模式。

---

## 33.4 数值积分：Simpson 规则并行化

```rust
use rayon::prelude::*;

// 数值积分 ∫₀¹ f(x) dx，用矩形法（n 个子区间并行）
fn integrate(f: impl Fn(f64) -> f64 + Send + Sync, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    (0..n)
        .into_par_iter()
        .map(|i| {
            let x = a + (i as f64 + 0.5) * h;   // 中点
            f(x) * h
        })
        .sum()
}

fn main() {
    let result = integrate(|x| x * x, 0.0, 1.0, 1_000_000);
    println!("∫₀¹ x² dx ≈ {result}");   // 期望 ≈ 1/3
}
```

> ⚠️ 注意：`impl Fn(...)` 这类 trait bound **不自动带 Send/Sync**，所以要手写 `+ Send + Sync`：rayon 的 `map` 闭包必须 `Send`（能搬到 worker 线程）+ `Sync`（多线程同时持有引用）。只写 `+ Sync` 会报 ``the trait bound ... is not satisfied`` / 提示 `Send` 未满足——这是 Rust 新手最常见的 rayon trait bound 报错点。

---

## 33.5 线性代数场景：行级别并行

结合第 31/32 章：对矩阵按行并行处理

```rust
use rayon::prelude::*;

// 对 DMatrix 的每一行做范数计算（示意）
fn row_norms(matrix: &[Vec<f64>]) -> Vec<f64> {
    matrix
        .par_iter()                         // 并行行
        .map(|row| row.iter().map(|x| x * x).sum::<f64>().sqrt())
        .collect()
}

fn main() {
    let rows = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
    println!("{:?}", row_norms(&rows));
}
```

> 什么时候不值得并行？任务本身太小（单次操作 <微秒级），并行反而因调度开销变慢。经验阈值：**单次任务至少 10~100 微秒**才值得开并行。
>
> 注意上面用 `&[Vec<f64>]` 是为了不引入 ndarray；真用第 31 章的 `Array2` 时，`ndarray` 有 `rows()` 但**没有并行行迭代器**，标准做法是 `(0..m).into_par_iter().map(|i| matrix.row(i).dot(&matrix.row(i)).sqrt())`，或给 ndarray 开 `rayon` feature 用 `par_azip!`/`Zip::par_for_each`。

---

## 33.6 rayon 线程安全的自动保证

rayon 能"自动保证安全"的关键：
- worker 只会复制你闭包里捕获的 **Send + Sync** 数据；
- `&[T]`（共享引用）默认 Send + Sync → 并行只读天然可以；
- 你不可能把 `RefCell`/`Rc`（非 Sync）默默传进 worker——编译期拒绝（第 19/22 章知识的实战回响）。

```rust
use std::rc::Rc;
// Rc 不能进 rayon worker:
// let shared = Rc::new(1);
// v.par_iter().map(|_| *shared).sum()   // ❌ Rc<i32> is not Sync
// 改成:
// let shared = 1;  // 值类型 Copy 直接捕获
```

---

## 🎯 本章实战 + 验收标准

**任务：蒙特卡洛期权定价（或投资组合模拟）**

1. 用几何布朗运动模拟价格路径 100 万次。
2. 并行计算期望到期价格（折现）。
3. 对比串行/并行耗时（`std::time::Instant`）。
4. 验证并行比串行快 2~4 倍（核数相关）。

**扩展任务**
1. 用 `par_iter().fold()` 做并行分区归约。
2. 对一个 5000x5000 矩阵做按行并行标准化。
3. 尝试故意传入 `Rc` 捕获，观察编译错误（理解 Sync）。

**验收标准**
1. `.par_iter()` 一行改并行。
2. `fold` + `sum` 分治汇总模式。
3. 记得给闭包加 `Sync` bound。
4. 判断"任务太小不值得并行"的阈值直觉。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 闭包少 Sync | trait bound 报错 | 参数加 `+ Sync` |
| Rc 在并行里 | not Sync | 换 Arc 或值捕获 |
| 共享随机数状态 | 竞态/重复 | 每 worker 自己 rand::rng() |
| 小任务还要并行 | 反而更慢 | 阈值判断或批量 |
| par_iter 里 panic | 其他任务被中止，panic 传给调用者 | rayon 会 unwrap 传播（`sum()` 等直接 panic），需要容错就返回 `Result` 再 `collect::<Result<Vec<_>,_>>()` |

---

## 本章小结

- rayon 一行并行：`.par_iter()` / `.par_iter_mut()` / `.into_par_iter()`。
- 蒙特卡洛/数值积分等高算量场景收益显著。
- 线程安全由编译期保证（Send/Sync），写错编译不过。
- 任务太小不值得并行；大任务先测基准再上。

**进阶阅读**
- rayon 官方 README（含设计原理）
- Rust Builders《并行编程模式》

---

## 📁 本章可运行样例索引（temple/ch33）

本章共 3 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch33 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `parallel_fold_reduce.rs` | 并行归约与分治 fold（算力管够，正确性为王） | `cargo run -p ch33 --bin parallel_fold_reduce` |
| `monte_carlo_pi.rs` | 蒙特卡洛法估算 π（并行随机抽样） | `cargo run -p ch33 --bin monte_carlo_pi` |
| `par_iter_map.rs` | par_iter / par_iter_mut / into_par_iter 三剑客 | `cargo run -p ch33 --bin par_iter_map` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`pi_estimate()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. `.iter()` 和 `.par_iter()` 差在哪？（→33.2）
2. 蒙特卡洛的随机数为何要线程本地？（→33.3）
3. 闭包加 `Sync` bound 是为什么？（→33.4/33.6）
4. 并行何时不值得？（→33.5）