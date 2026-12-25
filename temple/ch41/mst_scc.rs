// 第41章 样例3：最小生成树 / 强连通分量 / 连通分量
use petgraph::algo::{kosaraju_scc, min_spanning_tree};
use petgraph::graph::{DiGraph, UnGraph};

fn main() {
    // ============ 最小生成树（Kruskal） ============
    let mut ug: UnGraph<&str, f64> = UnGraph::new_undirected();
    let a = ug.add_node("a");
    let b = ug.add_node("b");
    let c = ug.add_node("c");
    let d = ug.add_node("d");
    ug.add_edge(a, b, 1.0);
    ug.add_edge(b, c, 2.0);
    ug.add_edge(c, d, 3.0);
    ug.add_edge(a, d, 10.0);
    ug.add_edge(a, c, 4.0);

    let mst = min_spanning_tree(&ug);
    // MinSpanningTree 迭代 Element 枚举（Edge 变体携带边引用）
    let mut mst_weight = 0.0f64;
    let mut mst_edges = 0usize;
    for e in mst {
        if let petgraph::data::Element::Edge { weight, .. } = e {
            mst_weight += weight;
            mst_edges += 1;
        }
    }
    println!("MST 总权重 = {mst_weight}");
    // 最小生成树权重 = 1+2+3 = 6（a-b-c-d 链，a-d=10 与 a-c=4 被裁掉）
    assert!((mst_weight - 6.0).abs() < 1e-9, "MST 权重应为 6, 得到 {mst_weight}");
    // 4 个节点的树必有 n-1 = 3 条边
    assert_eq!(mst_edges, 3);

    // ============ 强连通分量（有向图） ============
    let mut dg: DiGraph<i32, ()> = DiGraph::new();
    let v0 = dg.add_node(0);
    let v1 = dg.add_node(1);
    let v2 = dg.add_node(2);
    let v3 = dg.add_node(3);
    dg.add_edge(v0, v1, ());
    dg.add_edge(v1, v2, ());
    dg.add_edge(v2, v0, ()); // 0,1,2 形成环
    dg.add_edge(v2, v3, ()); // 3 单独汇点

    let scc = kosaraju_scc(&dg);
    println!("强连通分量数 = {}", scc.len());
    for sys in &scc {
        let members: Vec<i32> = sys.iter().map(|&n| dg[n]).collect();
        println!("  SCC: {members:?}");
    }
    // 两个分量：{0,1,2} 与 {3}
    assert_eq!(scc.len(), 2);

    // ============ 连通分量（无向图） ============
    let mut ug2: UnGraph<i32, ()> = UnGraph::new_undirected();
    let p0 = ug2.add_node(0);
    let p1 = ug2.add_node(1);
    let p2 = ug2.add_node(2);
    let p3 = ug2.add_node(3);
    ug2.add_edge(p0, p1, ());
    ug2.add_edge(p2, p3, ()); // {0,1} 与 {2,3} 两个连通块
    let comps = petgraph::algo::connected_components(&ug2);
    println!("无向连通分量数 = {comps}");
    assert_eq!(comps, 2);

    // ============ 环图 vs 树（用于判断连通性） ============
    // 语义：MST 用于找"最小成本连通"，标准答案即上述
    println!("✅ mst_scc 全部断言通过");
}