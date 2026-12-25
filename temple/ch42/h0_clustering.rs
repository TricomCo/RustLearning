// 第42章 样例1：0维持续同调（∪族）=== 聚类树
// H0 出生/死亡：点云按距离逐边合并，等价于 MST(Kruskal)。
// 用并查集记录"每次合并时的距离 = 出生"，真正长寿命的合并才是簇。
use petgraph::unionfind::UnionFind;

/// 0 维持续同调：输入权重边，返回每个成功合并的出生距离
/// （死亡 = Infinity，因为单连通后不再消失；更精确可按层次树记 death）
fn h0_births(n: usize, edges: &mut Vec<(usize, usize, f64)>) -> Vec<f64> {
    edges.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    let mut uf = UnionFind::new(n);
    let mut births = Vec::new();
    for &(u, v, w) in edges.iter() {
        if uf.union(u, v) {
            births.push(w);
        }
    }
    births
}

/// 手动快捷并查集（无第三方依赖，方便独立验证）
fn h0_manual(n: usize, edges: &[(usize, usize, f64)]) -> Vec<f64> {
    let mut es: Vec<_> = edges.to_vec();
    es.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut Vec<usize>, x: usize) -> usize {
        let mut r = x;
        while parent[r] != r {
            r = parent[r];
        }
        // 路径压缩
        let mut p = x;
        while parent[p] != r {
            let next = parent[p];
            parent[p] = r;
            p = next;
        }
        r
    }
    let mut births = Vec::new();
    for (u, v, w) in es {
        let ru = find(&mut parent, u);
        let rv = find(&mut parent, v);
        if ru != rv {
            parent[ru] = rv;
            births.push(w);
        }
    }
    births
}

fn main() {
    // ---- 两簇明显分离的点云（3+3 点）----
    // 簇 A: (0,0)(0.1,0)(0,0.1)；簇 B: (5,5)(5.1,5)(5,5.1)
    let pts: Vec<(f64, f64)> = vec![
        (0.0, 0.0), (0.1, 0.0), (0.0, 0.1),
        (5.0, 5.0), (5.1, 5.0), (5.0, 5.1),
    ];
    let n = pts.len();
    let mut edges = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let d = ((pts[i].0 - pts[j].0).powi(2) + (pts[i].1 - pts[j].1).powi(2)).sqrt();
            edges.push((i, j, d));
        }
    }
    let births = h0_births(n, &mut edges);
    // 合并 6 个点成为 1 个分量，会有 n-1=5 次合并
    println!("出生距离序列: {births:.3?}");
    assert_eq!(births.len(), n - 1);
    // 前两次合并几乎相同（簇内有 0.1、0.1、0.141 级），最后一次是跨簇巨大距离 ~7.07
    let gap = births[n - 2] - births[n - 3];
    println!("簇间空隙 = {gap:.3}（应远大于簇内间距）");
    assert!(gap > 2.0, "两簇应明显分离开，gap={gap}");

    // 长寿命判定：把 > 阈值(2.0) 的合并看作"新簇离开"，则存活簇数 = 2
    let eps = 2.0;
    let clusters = 1 + births.iter().filter(|&&w| w > eps).count();
    println!("ε={eps} 时存活簇数 = {clusters}");
    assert_eq!(clusters, 2);

    // ---- 与手写并查集对照 ----
    let mut edges2 = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let d = ((pts[i].0 - pts[j].0).powi(2) + (pts[i].1 - pts[j].1).powi(2)).sqrt();
            edges2.push((i, j, d));
        }
    }
    let manual = h0_manual(n, &edges2);
    println!("手写并查集:{manual:.3?} vs petgraph:{births:.3?}");
    for (a, b) in births.iter().zip(&manual) {
        assert!((a - b).abs() < 1e-12);
    }

    // ---- 纯噪声点云：出生均匀 → 没有显著长条 ----
    let noisy: Vec<(f64, f64)> = vec![(0.0, 0.0), (0.9, 0.2), (1.7, 0.8), (2.6, 1.3)];
    let n2 = noisy.len();
    let mut e3 = Vec::new();
    for i in 0..n2 {
        for j in (i + 1)..n2 {
            let d = ((noisy[i].0 - noisy[j].0).powi(2) + (noisy[i].1 - noisy[j].1).powi(2)).sqrt();
            e3.push((i, j, d));
        }
    }
    let births_noisy = h0_births(n2, &mut e3);
    println!("噪声点云出生: {births_noisy:.3?}");
    // 噪声：最大合并距离/最小合并距离 比接近 1 → 无显著间隙
    let ratio = births_noisy.last().unwrap() / births_noisy.first().unwrap();
    println!("噪声 gap 比 = {ratio:.2}（结构数据会远大于此）");

    println!("✅ h0_clustering 全部断言通过");
}