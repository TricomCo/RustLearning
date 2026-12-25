# 第 44 章 · GPUI 界面开发

> **本章目标**：用 Zed 编辑器的 UI 框架 `gpui` 做出**真正能跑的跨平台桌面界面**，理解"保留模式 + Entity + 手动 notify"这套模型，并能把前 43 章的数值结果搬上屏幕。
> 学完你将能：写最小窗口、做带状态的计数器、用 flexbox 子集排版、用 `canvas` 自绘、以及判断什么时候**不该**用 GPUI。

---

## 44.1 先定位：GPUI 是什么、不是什么

| 项目 | 定位 | 渲染方式 | 适合 |
|------|------|----------|------|
| **gpui** | Zed 编辑器的 UI 框架，2025 年起拆库并发布到 crates.io（当前 0.3.0，Apache-2.0） | 自绘（wgpu/Metal/D3D），无系统控件 | 高性能桌面工具、编辑器、数据面板 |
| **egui** | 即时模式，最容易上手 | 自绘 | 调试面板、工具原型 |
| **iced** | Elm 架构（消息 → 状态 → 视图） | 自绘 | 中小型跨平台应用 |
| **slint** | 自带声明式 DSL（`.slint` 文件） | 自绘 | 需要 UI/逻辑分离的嵌入式与桌面 |
| **Tauri** | Web 前端 + Rust 后端 | 系统 WebView | 会 Web 技术栈、要快速出壳 |
| **Qt / Flutter** | 老牌/成熟，有可视化编辑器 | 混合/自绘 | 大型商业应用、要拖拽式设计器 |

三条最容易踩的认知：

1. **GPUI 没有可视化编辑器**（不像 Qt Designer / Flutter 有拖拽）。界面是 Rust 代码里 `div()` 链式写出来的，改样式 = 改代码重编译。
2. **GPUI 不是游戏引擎**。它没有场景图、没有精灵批处理、没有固定 60Hz 游戏循环、没有物理/音频/资源管线。做游戏该用 `bevy`（ECS）或 Godot（用 `godot-rust` 绑 Rust）；GPUI 的强项是"窗口 + 文字 + 布局 + 成千上万行列表还流畅"。
3. **API 还在快速演进**。网上 2024 年的 GPUI 教程基本都是错的：`Model<T>` 已改名 `Entity<T>`、`cx.new_model(...)` 已取消、`Application::new()` 已由 `gpui_platform::application()` 取代。**只信 0.3.0 的 `examples/` 目录**。

---

## 44.2 依赖与最小窗口

```toml
[dependencies]
gpui = "0.3"
gpui_platform = "0.3"    # 平台层（窗口/事件循环的入口 application() 在这里）
```

```rust
use gpui::{
    App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};
use gpui_platform::application;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x1e1e2e))
            .text_xl()
            .text_color(rgb(0xcdd6f4))
            .child("Hello, GPUI!")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(480.), px(320.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Hello),      // 每个窗口的根 view 是一个 Entity
        )
        .detach_and_log_err(cx);            // 开窗失败只打日志，不 panic
        cx.activate(true);                  // 抢焦点（不加的话窗口可能开在后台）
    });
}
```

四个必记点：

- **入口是 `application().run(|cx: &mut App| ...)`**，回调接收 `&mut App`。`App` 是全局状态/资源池，`Context<T>` 是"某个 view 的上下文"，别混。
- **`WindowOptions` 是结构体而不是构造器**，用 `..Default::default()` 只改想改的字段。
- **`.detach_and_log_err(cx)`**：`open_window` 返回 `Result`，`detach` 后把错误转成日志。想自己处理就用 `?`（那 `run` 的闭包得能返回 Result）。
- **`cx.activate(true)`** 决定窗口是否立刻获得焦点——少这一句常见的表现是"窗口开了但在后面"。

> ⚠️ **工具链要求（实测结论）**：`gpui 0.3.0` 用了两个**尚未进 stable 的 std 特性**——`gpui-macros` 的 `str::trim_prefix`（`E0658: trim_prefix_suffix`）和 `gpui` 本体的 `DropGuard`（`E0658: drop_guard`）。所以：
>
> - **rustc 1.99 stable：编不过**（卡在依赖里，不是你的代码问题）；
> - **nightly 1.103.0：本章 44.2 / 44.3 / 44.5 三段代码全部 `cargo +nightly build` 通过**（0 warning）；
> - 装不上 nightly 多半是网络，走镜像：`$env:RUSTUP_DIST_SERVER="https://rsproxy.cn"; rustup toolchain install nightly`，之后 `cargo +nightly run`。
>
> 这两个特性进 stable（或 gpui 换掉它们）之后可回到 stable —— **以 `cargo build` 的真实结果为准**，别信任何教程的"直接 cargo run"。

---

## 44.3 状态与更新：Entity + notify

GPUI 是**保留模式（retained）+ 手动通知**：
- 数据放在 `Entity<T>` 里（引用计数 + 内部可变，等价于 `Rc<RefCell<T>>` 的框架版）。
- 改完数据调 `cx.notify()`，框架才重画这个 view；不 notify 就不画。
- 每帧 `render()` 重新生成一棵 Element 树（树是临时的，状态不在树里）。

```rust
use gpui::{
    App, AppContext, Bounds, Context, Entity, Render, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct Counter {
    count: i32,
}

impl Counter {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self { count: 0 }
    }
    fn inc(&mut self, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();                    // ← 少了这句，点一百次界面也不动
    }
}

struct CounterApp {
    counter: Entity<Counter>,
}

impl Render for CounterApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.counter.read(cx).count;   // Entity::read 只要 &App
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .size_full()
            .bg(rgb(0x181825))
            .child(
                div()
                    .text_2xl()
                    .text_color(rgb(0xcdd6f4))
                    .child(format!("计数: {count}")),
            )
            .child(
                div()
                    .id("inc")                          // 要响应点击就必须给 id
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x89b4fa))
                    .cursor_pointer()
                    .child("加一")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.counter.update(cx, |c, cx| c.inc(cx));   // 改子实体
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(360.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| CounterApp {
                    counter: cx.new(Counter::new),   // 子实体也在 App/Context 上创建
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

新旧 API 对照（查教程时最容易懵的地方）：

| 旧写法（2024 教程常见） | 0.3.0 现在 |
|---|---|
| `Model<T>` / `View<T>` | `Entity<T>` |
| `cx.new_model(|cx| ...)` | `cx.new(|cx| ...)` |
| `ViewContext<T>` | `Context<T>` |
| `Application::new().run(...)` | `gpui_platform::application().run(...)` |
| `window.open(...)` | `cx.open_window(...)` |

---

## 44.4 布局与样式：flexbox 的一个子集

GPUI 用 Taffy 做 flex 布局，写法和 CSS flex 高度相似，但**全部是方法链、单位必须显式 `px()`/`rem()`**。

| 意图 | GPUI 写法 |
|---|---|
| 变成 flex 容器 | `.flex()`（不是 `flex()` 元素！没有 `flex()` 这个元素） |
| 主轴方向 | `.flex_col()` / `.flex_row()`（默认 row） |
| 间距 | `.gap_2()`、`.gap_x_4()`、`.gap_y_1()` |
| 内边距 / 外边距 | `.p_4()` `.px_3()` `.py_2()` / `.m_2()` |
| 尺寸 | `.size_full()` `.w(px(200.))` `.h_full()` `.size(px(40.))` |
| 对齐 | `.justify_center()` `.items_center()` `.justify_between()` |
| 背景 / 文字色 | `.bg(rgb(0x1e1e2e))` `.text_color(rgb(0xcdd6f4))` |
| 圆角 / 边框 | `.rounded_md()` `.border_1()` `.border_color(rgb(0x45475a))` |
| 子节点 | `.child(...)`（单个）/ `.children(iter)`（批量） |
| 文字 | 直接 `.child("文本")` 或 `.child(format!(...))`；字号用 `.text_xl()` `.text_2xl()` |

> ⚠️ 只写 `.flex()` 但忘了容器要占地方（`.size_full()` 或明确的宽高），会看到"界面一片空白"——因为容器高度是 0。

---

## 44.5 自绘：`canvas` + `paint_quad` / `paint_path`

需要画板、波形、热力图这类"不是矩形盒子"的东西时，用 `canvas(prepaint, paint)`：

```rust
use gpui::{Bounds, PathBuilder, Pixels, Render, Window, canvas, div, point, prelude::*, px, rgb};

// 放进 render() 的返回树里
fn waveform(width: Pixels) -> impl IntoElement {
    canvas(
        |_, _, _| {},                                   // prepaint：可以在这一帧准备路径/缓存
        move |bounds, _, window, _cx| {                 // paint：真正往窗口里画
            // 1) 画矩形（背景条）
            window.paint_quad(gpui::fill(bounds, rgb(0x313244)));

            // 2) 画折线（路径）
            let mut builder = PathBuilder::stroke(px(2.));
            let n = 200;
            for i in 0..n {
                let x = bounds.left() + width * (i as f32 / n as f32);
                let y = bounds.center().y + px(40.) * ((i as f32 * 0.2).sin());
                if i == 0 { builder.move_to(point(x, y)); } else { builder.line_to(point(x, y)); }
            }
            if let Ok(path) = builder.build() {
                window.paint_path(path, rgb(0x89b4fa));
            }
        },
    )
    .size_full()
}
```

补充事实（都来自 0.3.0 的 `examples/painting.rs`）：

- `canvas` 的 `paint` 回调签名是 `FnOnce(Bounds<Pixels>, T, &mut Window, &mut App)`，第二个参数是 prepaint 的返回值（上面用 `()` 占位）。
- 画矩形有两条路：低层 `window.paint_quad(quad(bounds, px(0.), color, px(0.), transparent_black(), Default::default()))`，或便捷函数 `gpui::fill(bounds, color)`（内部就是转成 `quad`）。
- 路径用 `PathBuilder::fill()` 闭合填充、`PathBuilder::stroke(px(w))` 描边，可 `.dash_array(&[px(4.), px(2.)])` 做虚线。
- 大量重复图元（几千个）优先考虑 `uniform_list` / 自绘合并，而不是堆 `div()`。

---

## 44.6 把科学计算的结果搬上屏（ch31 → UI）

数据在 `Entity`，渲染层只读；重计算放后台任务，算完 notify：

```rust
use gpui::{Context, Entity, Render, Window, div, prelude::*, px, rgb};
use ndarray::array;

struct Series {
    values: Vec<f64>,          // 真实项目里来自 ch31 的 ndarray 计算结果
}

struct ChartView {
    series: Entity<Series>,
}

impl Render for ChartView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.series.read(cx).values.clone();
        let max = values.iter().cloned().fold(f64::MIN, f64::max).max(1e-12);

        div()
            .flex()
            .items_end()
            .gap_2()
            .h(px(160.))
            .bg(rgb(0x181825))
            .children(values.iter().map(|v| {
                div()
                    .w(px(24.))
                    .h(px((140.0 * (v / max)) as f32))
                    .bg(rgb(0x89b4fa))
            }))
    }
}

// 数据来源示意：ch31 的 ndarray
fn load() -> Series {
    let a = array![0.3, 0.7, 0.45, 0.9];
    Series { values: a.iter().cloned().collect() }
}
```

要点：**UI 线程里不要做大计算**。ndarray 的运算放到 `cx.background_executor().spawn(...)` 或 `std::thread`，算完用 `cx.spawn(...)` 回到 UI 上下文再 `notify`。

---

## 44.7 交叉编译与发布

| 目标 | 说明 |
|---|---|
| Windows | 需要 MSVC 工具链（`x86_64-pc-windows-msvc`）；GPU 走 D3D11/Metal 后端（`gpui_renderer_d3d11` 等） |
| macOS | Metal；`cargo run` 直接出原生窗口 |
| Linux | 需要 Vulkan/GL 与系统库（X11/Wayland 字体、`fontconfig` 等） |
| Web | 有 `wasm` 支持（`gpui_platform::web_init()` + `wasm-bindgen`），但生态尚早 |

打包仍是老一套：`cargo build --release` → 用 `cargo-bundle`/`cargo-wix`/`Inno Setup` 之类做安装包；中文字体记得**显式加载**（GPUI 不像浏览器那样自带字体回退，中文常常显示成方框，`examples/` 里有 `example_support::load_fonts` 的写法）。

---

## 常见陷阱速查

| 坑 | 现象 | 解法 |
|---|---|---|
| 改了状态没 `cx.notify()` | 界面完全不刷新 | 每次修改后调用 `cx.notify()` |
| 用 `Model` / `new_model` | 编译报"找不到类型/方法" | 0.3 是 `Entity` / `cx.new` |
| 忘 `cx.activate(true)` | 窗口在后台不聚焦 | 开窗后调用 |
| `.flex()` 容器没高度 | 一片空白 | 加 `.size_full()` 或明确 `.h(...)` |
| 可点击元素没 `.id()` | 点击没反应/事件丢失 | `.id("x")` 或 `.id(ElementId::Name(...))` |
| 在 render 里做重计算 | 卡顿、掉帧 | 计算挪到后台 executor，结果存 Entity |
| 中文显示成方块 | 缺字体 | 启动时显式加载支持中文的字体 |
| `gpui-macros` 编译失败（E0658） | 1.99 stable 上编不过 | 用 nightly，或 patch 掉 `trim_prefix` |
| 以为 GPUI 能直接做游戏 | 没有游戏循环/物理/精灵 | 用 bevy 或 Godot |

---

## 本章小结

- GPUI = 保留模式 + 自绘 + `Entity` 状态 + 手动 `notify`；强项是"桌面工具级 UI 的性能与可控性"。
- 入口是 `gpui_platform::application().run(|cx: &mut App| ...)`，开窗是 `cx.open_window(WindowOptions{..}, |_, cx| cx.new(...))`。
- 布局是 flexbox 子集，样式全靠方法链；自绘走 `canvas` + `paint_quad`/`paint_path`。
- 它**不替代**游戏引擎；跨平台游戏用 Godot + `godot-rust`，或 bevy。
- 与第 43 章的关系：拓扑/几何算出来的东西，最后总得有人看见——这一章就是"看见"的那一层。

**进阶阅读**
- `gpui` 官方仓库的 `examples/` 目录（hello_world / painting / input / uniform_list 是最值得抄的四个）
- `gpui` 文档站（2025 年上线的官方教程，注意对照版本号）
- Zed 编辑器源码（GPUI 最大规模的真实用例）

---

## 配套样例

```bash
cd temple/ch44
cargo run --bin retained_ui     # 无需 GPU/窗口：用纯 Rust 模拟 Model/notify/Render 的时序
```

`temple/ch44/retained_ui.rs` 不含任何 GUI 依赖，只把本章的核心思想（状态 → 脏标记 → 重绘）用 `Cell` 跑一遍并断言，所以能在 CI/无显卡环境下验证。里面三个角色正好对应本节的三个概念：结构体 UiState 是"窗口 + 实体"的替身，click_inc 是"改数据 + notify"的替身，draw_if_dirty 是"只在脏了才重绘"的渲染循环替身（连点 3 次只重绘 1 帧，断言直接钉住了"批量变更合并成一帧"这条性质）。真正的窗口代码需要 `gpui`，按 44.2 的依赖单独建工程。

---

## 自测

1. `Entity<T>` 与 `Rc<RefCell<T>>` 在职责上有什么对应关系？框架额外替你做了什么？
2. 为什么 `render()` 里不能做重计算？应该把计算放到哪里、怎么把结果送回来？
3. 一个可点击的 `div()` 少了 `.id()` 会发生什么？
4. 想画 5 万根柱状图，用 `div()` 堆还是 `canvas`/`uniform_list`？为什么？
5. 如果要求"三平台 + 手机端"，GPUI 现在够用吗？该选什么？
