# 第 42 章 · 计算拓扑 TDA：持续同调（Persistent Homology）

> **本章目标**：掌握拓扑数据分析（TDA）的核心算法与 Rust 实现——单纯复形、Filtration、边界矩阵、持续同调与持久图。
> 学完你将能：理解 TDA 的主流流程（点云 → Vietoris-Rips 复形 → 持续同调 → 持久图），用手写或 crate 生成 HD 特征。
>
> 本章对"拓扑"方向是对传统图论（ch41）的升维：从计算图里的形状，进入计算"洞"的代数拓扑。

> 完整样例位于 `temple/ch42`，依赖如下：

```toml
[dependencies]
petgraph = "0.8"
rand = "0.10"
```

---

## 42.1 从点云到形状：TDA 要解决什么

数据是一个个散点，但我们感兴趣的是**其中隐藏的形状**——连通分量（0维同调）、环/洞（1维）、空洞/球（2维）等拓扑特征。

| 维度 | 拓扑特征 | 现实解读 |
|------|---------|---------|
| H0 | 连通分量数 | 聚类簇数 |
| H1 | 环 | 管状结构 / 周期 |
| H2 | 空洞 | 包裹的腔体 |

**持续同调**：追踪"随着尺度 ε 增大，特征如何出生与死亡"，用持久图表达。

---

## 42.2 核心流水线

```
点云 → 距离矩阵 → 过滤复形(Vietoris-Rips) → 边界矩阵 → 持续同调 → (persistence pairs)
                                                   └── 可视化: 持久图 / 条形码
```

关键术语：
- **单纯形（simplex）**：点(0维)、边(1)、三角形(2)、四面体(3)...
- **复形（complex）**：对单纯形集合封闭于其所有面
- **过滤（filtration）**：随阈值 ε 递增的嵌套复形序列
- **持续（persistence）**：特征"生存"的区间 [birth, death]

---

## 42.3 最小实现：0 维持续同调（聚类树）

0 维同调等价于**最小生成树**合并过程（Kruskal），每条边合并两个分量时标记"出生/死亡"：

```rust
use petgraph::unionfind::UnionFind;

/// 0 维持久同调 = Kruskal 合并过程
/// 每个点在 t=0 出生；一条边把两个分量合并时，其中一个分量"死亡"，死亡时间 = 该边的距离
fn h0_persistence(n: usize, edges: &mut [(usize, usize, f64)]) -> Vec<(f64, f64)> {
    edges.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());   // 距离升序
    let mut uf = UnionFind::new(n);
    let mut pairs = Vec::new();
    for &(u, v, w) in edges.iter() {
        if uf.union(u, v) {
            pairs.push((0.0, w));   // 本是一条真合并：有个分量在 ε=w 处被吞掉
        }
        // union 返回 false = 两端本来就同分量 → 这条边造出的是一个"环"，不产生 H0 死亡
    }
    pairs
}

fn main() {
    let n = 3;
    let mut edges = vec![(0, 1, 1.0), (1, 2, 1.1), (0, 2, 2.0)];
    let pairs = h0_persistence(n, &mut edges);
    // [(0.0, 1.0), (0.0, 1.1)] —— 两次合并各杀死一个分量
    // 剩下的 1 个分量没有 pair，即"无穷长条"（H0 的 Betti 数）
    println!("H0 持久对: {pairs:?}");
}
```

> 0 维持久图里"长存活"的条表示**真实连通结构**；短条=噪声。这就是"骨头"与"皮肉"的自动识别。

---

## 42.4 一般维数：边界矩阵 + 消元（简化算法）

对完整持续同调，标准方法是**边界矩阵消元**（C++ 里 Gudhi/PHAT 的标准做法），通用实现较长：

完整实现只有 60 行左右：把复形按 filtration 排好序，每列存一个"面的下标集合"（Z2 下集合就是链），然后列约简。下面是**可运行**的最小版（std-only，附实测输出）：

```rust
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
struct Simplex {
    verts: Vec<usize>,
    birth: f64,
}

/// 真面：去掉一个顶点；0-单纯形的边界是空集
fn faces(s: &Simplex) -> Vec<Vec<usize>> {
    if s.verts.len() <= 1 {
        return vec![];
    }
    (0..s.verts.len())
        .map(|i| {
            let mut v = s.verts.clone();
            v.remove(i);
            v
        })
        .collect()
}

fn main() {
    // 三角复形：3 顶点 t=0，3 条边 t=1，1 个三角形 t=2
    let mut sx = vec![
        Simplex { verts: vec![0], birth: 0.0 },
        Simplex { verts: vec![1], birth: 0.0 },
        Simplex { verts: vec![2], birth: 0.0 },
        Simplex { verts: vec![0, 1], birth: 1.0 },
        Simplex { verts: vec![1, 2], birth: 1.0 },
        Simplex { verts: vec![0, 2], birth: 1.0 },
        Simplex { verts: vec![0, 1, 2], birth: 2.0 },
    ];
    // filtration 合法性：先按时间、同时间按维数升序（面一定排在体前面）
    sx.sort_by(|a, b| {
        a.birth.partial_cmp(&b.birth).unwrap().then(a.verts.len().cmp(&b.verts.len()))
    });

    // 边界矩阵 ∂：列 j = σ_j 的真面下标集合（Z2：异或就是集合对称差）
    let mut cols: Vec<BTreeSet<usize>> = (0..sx.len())
        .map(|j| {
            faces(&sx[j])
                .iter()
                .map(|f| sx.iter().position(|s| &s.verts == f).expect("面必须在复形里"))
                .collect()
        })
        .collect();

    // 列约简：low(j)=列内最大行号；遇到同 low 的旧列就异或
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for j in 0..cols.len() {
        loop {
            let low = match cols[j].iter().next_back() { Some(&l) => l, None => break };
            match (0..j).find(|&k| cols[k].iter().next_back() == Some(&low)) {
                Some(k) => cols[j] = cols[j].symmetric_difference(&cols[k]).copied().collect(),
                None => { pairs.push((low, j)); break; }   // σ_low 出生，σ_j 消灭它
            }
        }
    }

    for (i, j) in &pairs {
        println!(
            "H{} 持久对: [{:.1}, {:.1})  σ{:?} 出生、σ{:?} 消灭",
            sx[*i].verts.len() - 1, sx[*i].birth, sx[*j].birth, sx[*i].verts, sx[*j].verts
        );
    }
    // 约简后仍是零列、又没被任何列消灭 → 无穷长条（真正的 Betti 数）
    let dying: Vec<usize> = pairs.iter().map(|&(i, _)| i).collect();
    for i in (0..sx.len()).filter(|i| cols[*i].is_empty() && !dying.contains(i)) {
        println!("H{} 无穷长条: [{:.1}, ∞)  σ{:?}", sx[i].verts.len() - 1, sx[i].birth, sx[i].verts);
    }
}
```

实测输出（本机 rustc 1.9x 直接跑）：

```
H0 持久对: [0.0, 1.0)  σ[1] 出生、σ[0, 1] 消灭
H0 持久对: [0.0, 1.0)  σ[2] 出生、σ[1, 2] 消灭
H1 持久对: [1.0, 2.0)  σ[0, 2] 出生、σ[0, 1, 2] 消灭
H0 无穷长条: [0.0, ∞)  σ[0]
```

读法：3 个点 → 3 个 H0 分量；两条边各吞掉一个；最后整个三角形把那条"环"在 t=2 填实，所以 H1 只活了 [1,2)，剩下 1 个 H0 长条 = 复形始终连通。

> 生产实现建议：Rust 生态里 `phat`（C++ 绑定）、`ripser` 绑定、或自家 mini 版都行。真正要优化的只有两件事：**列压缩存储**（稀疏位集/`Vec<u32>` 而非 `BTreeSet`）与**清理（clearing）**——消元时清掉已配对的列能省掉大半工作量。

---

## 42.5 生产路线图

| 方法 | 说明 |
|------|------|
| 用 Python 工具链（gudhi） | 方便但性能一般 |
| 用 ripser-rs（绑定 C++） | 高速通用 |
| 完全 Rust 手写 | 教学清晰，规模受限 |

Rust 关切：内存安全 + 多核（rayon），在高维复形上规模升级有优势。

---

## 🎯 本章实战 + 验收标准

**任务**
1. 造一个圆环（环上的点云），计算 H0 与 H1 持久输出，观察圆环特征（一个长环）。
2. 用 0 维实现验证 2 个明显聚类的点云——持久图上应有 2 条长条。
3. 比较"纯噪声"点云持久图与"有结构"点云持久图特征。

**验收标准**
1. 说清 filtration 与出生/死亡。
2. 0 维同调可用并查集。
3. 理解边界矩阵与消元思路。
4. 能区分真实结构 vs 噪声（长条 vs 短条）。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 对策 |
|------|------|------|
| 点云未去重 | 重复点出 0 长度条 | 去冗余 |
| ε 上限太高 | 特征全部合并 | 设合理的过滤范围 |
| 高维复形爆炸 | 内存炸 | 限制 dim / 采样 |
| 只算 H0 | 忽略环/洞 | 至少到 H1 |

---

## 本章小结

- TDA：把"形状"变成可计算的特征（连通/环/洞的出生-死亡）。
- 0 维 = 并查集；高维 = 边界矩阵消元。
- 生产用现成工具，Rust 提供性能与内存安全的升级路径。
- 持久图是论文里最常见的结果图。

**精选读物**
- Edelsbrunner, Harer. Computational Topology
- Otter et al. A Roadmap for the Computation of Persistent Homology
- ripser 论文（Bauer）

---

## 📁 本章可运行样例索引（temple/ch42）

本章共 2 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch42 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `h0_clustering.rs` | 0维持续同调（∪族）=== 聚类树 | `cargo run -p ch42 --bin h0_clustering` |
| `barcode_h0.rs` | 条形码(h0) 思想 —— ε 扫描下的连通分量演化 | `cargo run -p ch42 --bin barcode_h0` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`components_at()`, `dist()`, `h0_births()`, `h0_manual()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. Harmony / H0 在现实里对应什么？（→42.1）
2. filtration 的含义？（→42.2）
3. 0 维同调为什么用并查集？（→42.3）
4. 持久图怎么读以便区分噪声与结构？（→42.3 的"长条 vs 短条"，以及 42.4 的实测输出）