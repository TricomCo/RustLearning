# 第 41 章 · 图论与组合计算（petgraph）

> **本章目标**：掌握 Rust 图论利器 `petgraph`——图的构建、遍历、最短路径、最小生成树与基础网络分析。
> 学完你将能：用 petgraph 处理网络/拓扑关系问题，并为计算拓扑（TDA）与复形类应用打好图论地基。

---

## 41.1 为什么图论在研究里重要

图（Graph）是描述**关系结构**的通用语言：
- 网络（kmers 图、社交网络、交通网络）
- 生物学中的代谢 / 蛋白质相互作用网络
- 复形（Simplicial Complex）骨架
- 拓扑不变量与组合算法的基础

Rust 生态中 petgraph 是首选。

```toml
[dependencies]
petgraph = "0.8"
```

---

## 41.2 构建图：有向图 / 无向图 / 稠密稀疏

```rust
use petgraph::graph::{Graph, NodeIndex, UnGraph, DiGraph};
use petgraph::Undirected;

fn main() {
    // 有向图（DiGraph）
    let mut g: DiGraph<&str, i32> = Graph::new();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    g.add_edge(a, b, 1);
    g.add_edge(b, c, 2);
    println!("节点数 {} 边数 {}", g.node_count(), g.edge_count());

    // 无向图（UnGraph）
    let mut ug = UnGraph::<&str, f64>::new_undirected();
    let x = ug.add_node("x");
    let y = ug.add_node("y");
    ug.add_edge(x, y, 0.5);
}
```

对照表：

| 概念 | Python networkx | Rust petgraph |
|------|-----------------|---------------|
| 有向图 | `nx.DiGraph()` | `DiGraph<N, E>` |
| 无向图 | `nx.Graph()` | `UnGraph<N, E>` |
| 加边带权重 | `G.add_edge(i, j, w)` | `g.add_edge(i, j, w)` |
| 节点带数据 | attr | `N` 泛型 |

---

## 41.3 遍历：BFS / DFS

```rust
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::{Bfs, Dfs, Walker};

fn demo_traverse(g: &DiGraph<i32, ()>, start: NodeIndex) {
    // BFS
    let mut bfs = Bfs::new(g, start);
    println!("BFS 顺序:");
    while let Some(nx) = bfs.next(g) {
        println!("  node {}", g[nx]);
    }

    // DFS：同一套 Walker 接口
    let mut dfs = Dfs::new(g, start);
    while let Some(nx) = dfs.next(g) {
        println!("  dfs {}", g[nx]);
    }
}
```

> 📌 `Walker` trait 就在 `petgraph::visit` 里（0.6～0.8 路径没变过）。不 `use petgraph::visit::Walker` 就报 `no method named next found`——因为 `.next(g)` 是 trait 方法，不是 `Bfs` 的固有方法。

---

## 41.4 最短路径（Dijkstra / Bellman-Ford）

```rust
use petgraph::graph::{Graph, NodeIndex};
use petgraph::algo::{dijkstra, bellman_ford};

fn main() {
    let mut g: Graph<&str, f64> = Graph::new();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    g.add_edge(a, b, 2.0);
    g.add_edge(b, c, 3.0);
    g.add_edge(a, c, 6.0);

    // 单源最短路径
    let paths = dijkstra(&g, a, Some(c), |e| *e.weight());
    println!("dijkstra: {:?}", paths);

    // Bellman-Ford（含负权重/检测负环）
    match bellman_ford(&g, a) {
        Ok(res) => println!("bellman-ford dist: {:?}", res.distances),
        Err(_) => println!("存在负环"),
    }
}
```

---

## 41.5 最小生成树与连通分量

```rust
use petgraph::algo::{kosaraju_scc, min_spanning_tree};
use petgraph::data::Element;
use petgraph::graph::{DiGraph, UnGraph};

fn demo_mst(ug: &UnGraph<&str, f64>) {
    // 最小生成树（Kruskal）：返回 MinSpanningTree 迭代器，逐个吐出 Element
    // 注意：0.6 起就不再返回图了（老教程里的 `let mst = min_spanning_tree(&g); mst.edge_indices()` 是过期写法），
    //      只能遍历 Element::Edge 自己累加权重
    let (mut total, mut edges) = (0.0f64, 0usize);
    for e in min_spanning_tree(ug) {
        if let Element::Edge { weight, .. } = e {
            total += weight;
            edges += 1;
        }
    }
    println!("MST: {edges} 条边, 总权重 {total}");
}

fn demo_scc(dg: &DiGraph<&str, ()>) {
    // 强连通分量（有向）：返回 Vec<Vec<NodeIndex>>
    let scc = kosaraju_scc(dg);
    println!("强连通分量数: {}", scc.len());
}
```

---

## 41.6 拓扑与图：从图到复形

图是无向 1-复形。当引入 $k$-单纯形（三角形、四面体）时，就进入**单纯复形**的领域——这正好是 TDA 的计算基础（下一章 ch42）。

```rust
use petgraph::graph::UnGraph;

/// Vietoris–Rips 图：两点距离 ≤ eps 就加一条边
/// 点云 → 一族随 eps 生长的图 → 观察连通分量的"生灭"（这就是 ch42 持续同调的入口）
fn rips_graph(points: &[(f64, f64)], eps: f64) -> UnGraph<usize, f64> {
    let mut g = UnGraph::<usize, f64>::new_undirected();
    let idx: Vec<_> = (0..points.len()).map(|i| g.add_node(i)).collect();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[j];
            let d = ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt();
            if d <= eps {
                g.add_edge(idx[i], idx[j], d);
            }
        }
    }
    g
}

fn main() {
    let pts = [(0.0, 0.0), (0.5, 0.0), (5.0, 5.0), (5.4, 5.0)];
    for eps in [0.3, 1.0, 8.0] {
        let g = rips_graph(&pts, eps);
        println!("eps={eps}: {} 个节点, {} 条边", g.node_count(), g.edge_count());
    }
    // eps 小 → 两簇各自连通；eps 大到跨簇 → 图变整体连通（H0 的持续同调直觉）
}
```

> 📌 图论是通往复形与持续同调的落脚点，ch42 将正式进入拓扑数据分析。

---

## 🎯 本章实战 + 验收标准

**任务**
1. 用 petgraph 建一个带权无向图（5 节点），做 MST、邻接可视化。
2. Dijkstra 求最短路径，手算验证。
3. 对有向图求强连通分量。
4. （拓展）用图的连通分量检测大规模网络分簇。

**验收标准**
1. 有/无向图的构建与遍历。
2. `dijkstra` / `bellman_ford` 使用。
3. MST 与 SCC 概念及 API。
4. 复形与图的联系。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 对策 |
|------|------|------|
| 有向/无向混用 | 算法不适用 | 明确类型 |
| 权重类型不统一 | 类型错误 | 统一 f64/f32 |
| 忘记 `.weight()` 读取 | 默认 | 始终从边里取 |
| 稀疏大图 | 内存压力 | 用 CSR 或分区处理 |

---

## 本章小结

- petgraph 提供图全部主流算法。
- BFS/DFS/Dijkstra/Bellman-Ford/MST/SCC 是本线地基。
- 图的推广 = 单纯复形 = TDA 的入口。
- 下一章：转入持续同调，将图的分析方法升维。

**精选读物**
- petgraph 官方文档
- Cormen《算法导论》图论章节

---

## 📁 本章可运行样例索引（temple/ch41）

本章共 3 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch41 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `graph_traverse.rs` | 图的构建与 BFS/DFS 遍历 | `cargo run -p ch41 --bin graph_traverse` |
| `shortest_path.rs` | Dijkstra / Bellman-Ford 最短路径 | `cargo run -p ch41 --bin shortest_path` |
| `mst_scc.rs` | 最小生成树 / 强连通分量 / 连通分量 | `cargo run -p ch41 --bin mst_scc` |


## ✅ 本章自测

1. Dijkstra 与 Bellman-Ford 适用范围的差异？（→41.4）
2. 有向/无向图分别对应哪些算法？（→41.3/41.5）
3. 复形与图的区别？（→41.6）
4. 最小生成树的作用？（→41.5）