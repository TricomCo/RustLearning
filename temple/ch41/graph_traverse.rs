// 第41章 样例1：图的构建与 BFS/DFS 遍历
use petgraph::graph::{DiGraph, NodeIndex, UnGraph};
use petgraph::visit::{Bfs, Dfs};

fn main() {
    // ---- 有向带权图 ----
    let mut g: DiGraph<&str, i32> = DiGraph::new();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    g.add_edge(a, b, 1);
    g.add_edge(b, c, 2);
    println!("节点数 {} 边数 {}", g.node_count(), g.edge_count());
    assert_eq!(g.node_count(), 3);
    assert_eq!(g.edge_count(), 2);

    // ---- 无向带权图 ----
    let mut ug: UnGraph<&str, f64> = UnGraph::new_undirected();
    let x = ug.add_node("x");
    let y = ug.add_node("y");
    let z = ug.add_node("z");
    ug.add_edge(x, y, 0.5);
    ug.add_edge(y, z, 1.5);
    ug.add_edge(x, z, 2.0);
    println!("无向图: {} 节点 {} 边（双向重复计入）", ug.node_count(), ug.edge_count());
    assert_eq!(ug.edge_count(), 3);

    // ---- BFS / DFS 顺序 ----
    let mut bfs = Bfs::new(&g, a);
    let mut order_bfs = Vec::new();
    while let Some(n) = bfs.next(&g) {
        order_bfs.push(g[n]);
    }
    println!("BFS: {order_bfs:?}");
    assert_eq!(order_bfs, vec!["a", "b", "c"]); // 线图顺序与添加顺序一致

    let mut dfs = Dfs::new(&g, a);
    let mut order_dfs = Vec::new();
    while let Some(n) = dfs.next(&g) {
        order_dfs.push(g[n]);
    }
    println!("DFS: {order_dfs:?}");
    // DFS 沿 a->b->c 深度优先
    assert_eq!(order_dfs, vec!["a", "b", "c"]);

    // ---- 通过权重读取节点/边数据 ----
    let edge = g.find_edge(a, b).unwrap();
    println!("a->b 权重 = {}", g[edge]);
    assert_eq!(g[edge], 1);
    let _: NodeIndex = a;

    // 从邻接矩阵式逐个建图（自定义 5 节点单源）
    let mut g2: DiGraph<i32, f64> = DiGraph::new();
    let nodes: Vec<NodeIndex> = (0..5).map(|i| g2.add_node(i)).collect();
    let conns = [(0, 1, 1.0), (0, 2, 4.0), (1, 2, 2.0), (1, 3, 5.0), (2, 3, 1.0), (3, 4, 3.0)];
    for &(i, j, w) in &conns {
        g2.add_edge(nodes[i], nodes[j], w);
        g2.add_edge(nodes[j], nodes[i], w); // 无向化
    }
    println!("双向图边数 = {}", g2.edge_count());
    assert_eq!(g2.edge_count(), conns.len() * 2);

    // BFS 在双向图上按度展开
    let mut bfs2 = Bfs::new(&g2, nodes[0]);
    let mut n_visited = 0;
    while bfs2.next(&g2).is_some() {
        n_visited += 1;
    }
    println!("BFS 可达节点数 = {n_visited}");
    assert_eq!(n_visited, 5); // 连通

    println!("✅ graph_traverse 全部断言通过");
}