// 第41章 样例2：Dijkstra / Bellman-Ford 最短路径
use petgraph::algo::{bellman_ford, dijkstra};
use petgraph::graph::{DiGraph, NodeIndex};

fn main() {
    // 标准示例图：a-2-b-3-c / a-6-c
    let mut g: DiGraph<&str, f64> = DiGraph::new();
    let a = g.add_node("a");
    let b = g.add_node("b");
    let c = g.add_node("c");
    let d = g.add_node("d");
    g.add_edge(a, b, 2.0);
    g.add_edge(b, c, 3.0);
    g.add_edge(a, c, 6.0);
    g.add_edge(c, d, 1.0);

    // Dijkstra 单源全源距离
    let paths = dijkstra(&g, a, None, |e| *e.weight());
    println!("dijkstra 从 a: {paths:?}");
    assert!((paths[&c] - 5.0).abs() < 1e-9); // a->b->c = 5
    assert_eq!(paths[&b], 2.0);
    assert_eq!(paths[&d], 6.0); // a->b->c->d = 6 < a->c->d=7

    // 指定目标的提前终止语义（返回该节点的最短距离）
    let to_c = dijkstra(&g, a, Some(c), |e| *e.weight());
    assert!((to_c[&c] - 5.0).abs() < 1e-9);

    // Bellman-Ford（无负环正常）
    let bf = bellman_ford(&g, a).unwrap();
    println!("bellman-ford: {:?}", bf.distances);
    assert!((bf.distances[c.index()] - 5.0).abs() < 1e-9);

    // ---- 含负权重图（Dijkstra 不适用，Bellman-Ford 正常工作）----
    let mut gn: DiGraph<&str, f64> = DiGraph::new();
    let s = gn.add_node("s");
    let t = gn.add_node("t");
    let u = gn.add_node("u");
    gn.add_edge(s, t, 6.0);
    gn.add_edge(s, u, 10.0);
    gn.add_edge(u, t, -6.0); // 负边使 s->t 最短路径 = s->u->t = 4 < 6（且图无环，保证可解）
    let bf2 = bellman_ford(&gn, s).unwrap();
    println!("含负边 bellman-ford: {:?}", bf2.distances);
    assert!((bf2.distances[t.index()] - 4.0).abs() < 1e-9, "负边路径应更优");
    // 负数权重对 dijkstra 不适用——演示它的局限（此处直接说明）

    // ---- 负环检测 ----
    let mut gneg: DiGraph<&str, f64> = DiGraph::new();
    let n1 = gneg.add_node("1");
    let n2 = gneg.add_node("2");
    gneg.add_edge(n1, n2, 1.0);
    gneg.add_edge(n2, n1, -2.0); // 总循环权重 -1 < 0 => 负环
    match bellman_ford(&gneg, n1) {
        Ok(_) => panic!("应检测到负环"),
        Err(_) => println!("✅ 成功检测到负环（此图最小路径无限小）"),
    }

    // 手动验证最短路径：a->b->c->d 权重为 6 而非 a->c->d=7
    let edges_a_d_full = [(a, b, 2.0), (b, c, 3.0), (c, d, 1.0)];
    let w: f64 = edges_a_d_full.iter().map(|&(_, _, v)| v).sum();
    println!("手动验证 a->d 最短路径权重 = {w}");
    assert!((w - paths[&d]).abs() < 1e-12);

    let _: NodeIndex = b;
    println!("✅ shortest_path 全部断言通过");
}