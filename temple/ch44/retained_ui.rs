// 第44章 样例：状态驱动(保留模式) UI 最小模型
// 对应 GPUI 概念：application() -> Entity(数据) -> Render(投影) -> Element(渲染)
// 关键链路："状态在 Entity，画布在 Element，变化靠 cx.notify() 触发重绘"
// 本章用纯 Rust 模拟，在无 GPU/窗口环境下也能完整验证这套设计思想。
use std::cell::Cell;

// ---- Entity：数据层（GPUI 中为 Entity<Counter>）----
struct Counter {
    value: Cell<i32>,
}

// ---- notify：脏标记，UI 只在数据变更后重绘（对应 cx.notify()）----
struct UiState {
    counter: Counter,
    dirty: Cell<bool>,
    render_count: Cell<usize>,
}

impl UiState {
    fn new() -> Self {
        Self {
            counter: Counter { value: Cell::new(0) },
            dirty: Cell::new(true),
            render_count: Cell::new(0),
        }
    }

    /// 修改数据并标记需要重绘（GPUI: update + cx.notify()）
    fn click_inc(&self) {
        self.counter.value.set(self.counter.value.get() + 1);
        self.dirty.set(true);
    }

    /// 等价于 GPUI 渲染循环的"只在脏标记时重绘"
    fn draw_if_dirty(&self) {
        if self.dirty.replace(false) {
            self.render_count.set(self.render_count.get() + 1);
            let v = self.counter.value.get();
            println!(
                "  [render #{}] 绘制窗口: 计数值 = {v}（等价 Element 树的投影）",
                self.render_count.get()
            );
        }
    }
}

fn main() {
    let ui = UiState::new();
    println!("== GPUI 状态驱动 UI 概念模拟 (Entity/notify/Render) ====");

    // 初始渲染（dirty = true，第一帧）
    ui.draw_if_dirty();

    // 点击 3 次按钮：每次 value +1 并 notify
    println!("-- 用户点击 [加一] × 3 --");
    ui.click_inc();
    ui.click_inc();
    ui.click_inc();

    // 渲染循环：只画一帧（因为 3 次变更在渲染前合并）
    ui.draw_if_dirty();
    assert_eq!(ui.render_count.get(), 2, "批量变更应只触发一次重绘");

    // 无变化时不重绘（脏标记机制 = GPUI 的脏检查只更新需要区域）
    ui.draw_if_dirty();
    assert_eq!(ui.render_count.get(), 2, "无 notify 不应重绘");

    // 状态投影验证
    assert_eq!(ui.counter.value.get(), 3);

    // ---- 布局概念：flex 三卡片（文本表示 GPUI 中 flex()/child() 组合）----
    println!("\n-- flex 布局 (三卡片, 对应 ch44.4) --");
    let cards = [("CPU", 0.87), ("GPU", 0.92), ("MEM", 0.64)];
    for (name, load) in cards {
        let bar: String = (0..10)
            .map(|i| if (i as f64) < load * 10.0 { '█' } else { '░' })
            .collect();
        println!("  {name:>4}: [{bar}] {:.0}%", load * 100.0);
    }

    // ---- 与科学计算管线的配合：数据在模型，渲染层只读 ---- 
    println!("\n-- 科学计算 -> UI 显示 (对应 44.6 管线) --");
    let data = vec![1.0, 1.8, 3.4, 2.1, 4.2]; // 如 ch31 ndarray 输出
    let rows: String = data
        .iter()
        .map(|v| "█".repeat((v * 3.0) as usize))
        .collect::<Vec<_>>()
        .join("\n  ");
    println!("  数据条柱示意:\n  {rows}");

    println!("✅ retained_ui 全部断言通过");
}