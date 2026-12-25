// 第30章 收官样例：全书知识地图 · 毕业自检（对应正文 30.1 / 30.6 节）
const GROUPS: [(&str, &[&str]); 11] = [
    ("地基", &["1 Cargo", "2 类型", "3 控制流", "4 猜数字"]),
    ("核心", &["5 所有权", "6 借用", "7 生命周期"]),
    ("建模", &["8 struct/enum/match", "9 字符串", "10 集合"]),
    ("抽象", &["11 迭代器/闭包", "12 泛型", "13 trait", "14 dyn 多态"]),
    ("系统", &["15 错误处理", "16 文件IO", "17 模块/发布", "18 测试", "19 智能指针", "20 CLI+serde 实战"]),
    ("内存", &["21 Weak / 循环引用"]),
    ("并发", &["22 线程", "23 Channel", "24 锁/原子", "25 Tokio 异步"]),
    ("Web", &["26 Axum 路由", "27 sqlx 数据库", "28 JWT 中间件", "29 进销存 API"]),
    ("收官", &["30 知识地图"]),
    ("科学计算", &["31 ndarray", "32 nalgebra", "33 rayon 并行", "34 plotters 绘图", "35 FFI/Python", "36 数值优化", "37 自动微分", "38 稀疏矩阵", "39 ODE 模拟"]),
    ("前沿", &["40 李群与姿态", "41 petgraph 图论", "42 持续同调 TDA", "43 微分拓扑", "44 GPUI 界面"]),
];

fn main() {
    println!("== Rust 学习手册 · 全书知识地图 ==");
    for (group, chapters) in GROUPS {
        println!("【{group}】 {}", chapters.join(" → "));
    }

    let total = GROUPS.iter().map(|(_, chapters)| chapters.len()).sum::<usize>();
    assert_eq!(total, 44, "全书应为 44 章");
    println!("\n共 {total} 章。毕业主线推荐：A（Web 深潜）或 B（Tauri 桌面）。");
}