// 第42章 样例2：条形码(h0) 思想 —— ε 扫描下的连通分量演化
// 同构"持久图"，为便于字符打印，改用阶梯表输出。
fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// 在给定 ε 下统计连通分量数（暴力 BFS，置聚类可视化）
fn components_at(n: usize, edges: &[(usize, usize, f64)], eps: f64) -> usize {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        if w <= eps {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut seen = vec![false; n];
    let mut comps = 0;
    for s in 0..n {
        if !seen[s] {
            comps += 1;
            let mut stack = vec![s];
            seen[s] = true;
            while let Some(x) = stack.pop() {
                for &y in &adj[x] {
                    if !seen[y] {
                        seen[y] = true;
                        stack.push(y);
                    }
                }
            }
        }
    }
    comps
}

fn main() {
    // 圆环状点（8 点围一圈 + 1 圆心），模拟"H1 会出生但 H0 先看清结构"
    let pts: Vec<(f64, f64)> = (0..8)
        .map(|k| {
            let t = k as f64 * std::f64::consts::TAU / 8.0;
            (3.0 * t.cos() + 0.2, 3.0 * t.sin() + 0.3) // 基准点有噪声
        })
        .collect();
    let n = pts.len();
    let mut edges = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            edges.push((i, j, dist(pts[i], pts[j])));
        }
    }
    println!("ε 扫描 ✅ (环形点云)");
    let total_max = edges.iter().map(|e| e.2).fold(f64::MIN, f64::max);
    let steps = 12;
    let mut saw_8 = false;
    let mut saw_1 = false;
    for k in 0..=steps {
        let eps = total_max * (k as f64 / steps as f64);
        let c = components_at(n, &edges, eps);
        println!("ε={eps:6.2}  连通分量={c}");
        saw_8 |= c == 8;
        saw_1 |= c == 1 && k <= steps; // 最终全部连通
    }
    // 初期每个点孤立的连通分量 = 8（0维持久图的左端点）；终点合并 = 1
    assert!(saw_8, "ε 极小时应每个点独立");
    assert!(saw_1, "足够大 ε 应全连通");

    // 条形码 ASCII 输出（按出生时间画出每个分量的存活区间简化版）
    println!("\n—— 0维条形码 ——");
    println!("[出生-死亡] 每一格代表一个连通分量");
    // 仅供教学展示：列出排序后的合并事件
    let mut es = edges.clone();
    es.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for (i, e) in es.iter().enumerate() {
        if i > 16 {
            println!("  ... 后续合并省略");
            break;
        }
        println!("  合并 {:3.2} 点{}与点{}", e.2, e.0, e.1);
    }

    println!("✅ barcode_h0 全部断言通过");
}