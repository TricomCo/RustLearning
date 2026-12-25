# 第 34 章 · 论文级可视化：plotters

> **本章目标**：掌握 Rust 绘图库 `plotters`——生成论文级矢量图（SVG/PDF）与位图（PNG）。
> 学完你将能：画折线/散点/柱状/热力图、双坐标系、标注与图例；把这些图直接放入论文或报告。

---

## 34.1 为什么用 plotters

论文/报告里"图"意味着：
- 必须**矢量格式**（SVG/PDF/EPS）——放大不糊，排版无锯齿；
- 需要坐标轴、图例、网格、字号颜色精细控制；
- 数据驱动：程序里直接生成，不用截图再进 PS。

| 能力 | Python matplotlib | Rust plotters |
|------|-------------------|---------------|
| 折线/散点 | ✅ | ✅ |
| 矢量导出 SVG/PDF | ✅ | ✅ |
| 热力图 | ✅ | ✅ |
| 双轴副图 | ✅ | ✅ |
| 原生命令行友好 | 一般 | ✅（纯 Rust） |

---

## 34.2 依赖与环境

```toml
[dependencies]
plotters = "0.3"      # 默认 features 已含 svg_backend / bitmap_backend / bitmap_encoder
nalgebra = "0.35"
rand = "0.10"         # 34.5 热力图造随机数据
```

> 默认 features 全开就够用；刻意瘦身时至少要有 `svg_backend`（出 SVG）+ `bitmap_backend`、`bitmap_encoder`（出 PNG）。PDF 后端在 0.3 里是**未完成/实验**状态，论文投稿建议 SVG → Inkscape/LaTeX 转 PDF。

输出后端：
- 位图：`BitMapBackend`（图片从屏幕看）
- 矢量：`SVGBackend` / `PDFBackend`（进论文）

```rust
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("chart.png", (640, 480))
        .into_drawing_area();
    root.fill(&WHITE)?;

    // 绘图核心 API（见下节）
    Ok(())
}
```

---

## 34.3 折线图：一条学术曲线

```rust
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = SVGBackend::new("line.svg", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    // 1. 直角坐标（横轴 0~6.28, 纵轴 -1.1~1.1）
    let mut chart = ChartBuilder::on(&root)
        .caption("y = sin(x)", ("sans-serif", 32))
        .margin(30)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(0f64..6.28f64, -1.1f64..1.1f64)?;

    chart.configure_mesh().draw()?;

    // 2. 画曲线
    chart
        .draw_series(LineSeries::new(
            (0..=628).map(|i| {
                let x = i as f64 / 100.0;
                let y = x.sin();
                (x, y)
            }),
            &RED,
        ))?
        .label("sin(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));

    chart.configure_series_labels().border_style(&BLACK).draw()?;

    Ok(())
}
```

> 💡 SVG 后端出来就是矢量图，直接拖进 Word/LaTeX 排版，永不糊。

---

## 34.4 散点图 + 回归线（论文经典组合）

```rust
use plotters::prelude::*;
use nalgebra::{DMatrix, DVector};

// 最小二乘回归（第32章 SVD 伪逆）
fn linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len();
    let x = DMatrix::from_fn(n, 2, |r, c| if c == 0 { 1.0 } else { xs[r] });
    let y = DVector::from_column_slice(ys);
    let svd = x.clone().svd(true, true);
    let pinv = svd.pseudo_inverse(1e-12).unwrap();
    let beta = &pinv * &y;
    (beta[0], beta[1])  // （截距, 斜率）
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 模拟带噪数据: y = 0.5 + 2x + noise
    let xs: Vec<f64> = (0..30).map(|i| i as f64 * 0.1).collect();
    let ys: Vec<f64> = xs.iter().map(|x| 0.5 + 2.0 * x + (x * 3.7).sin() * 0.05).collect();
    let (b0, b1) = linear_fit(&xs, &ys);

    let root = BitMapBackend::new("scatter.png", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let x_max = xs.iter().cloned().fold(f64::MIN, f64::max);
    let y_max = ys.iter().cloned().fold(f64::MIN, f64::max);
    let (x_range, y_range) = ((-0.1..x_max+0.1), (-0.5..y_max+0.5));

    let mut chart = ChartBuilder::on(&root)
        .caption("数据点 + 回归直线", ("sans-serif", 28))
        .margin(30)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(x_range, y_range)?;
    chart.configure_mesh().draw()?;

    // 散点
    chart.draw_series(
        xs.iter().zip(ys.iter())
            .map(|(&x, &y)| Circle::new((x, y), 4, BLUE.filled())),
    )?;

    // 回归线
    chart.draw_series(LineSeries::new(
        [(0.0, b0), (x_max, b0 + b1 * x_max)],
        &RED,
    ))?
    .label("拟合线")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x+20, y)], &RED));

    chart.configure_series_labels().draw()?;
    Ok(())
}
```

---

## 34.5 热力图（矩阵可视化，比如判断矩阵/协方差）

```rust
use plotters::prelude::*;
use rand::RngExt;   // rand 0.10：gen() 改名 random()，trait 改名 RngExt

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("heatmap.png", (600, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    // 8x8 随机矩阵 → 热力
    let mut rng = rand::rng();
    let mat: Vec<Vec<f64>> = (0..8).map(|_| (0..8).map(|_| rng.random()).collect()).collect();

    let mut chart = ChartBuilder::on(&root)
        .caption("热量分布（示例）", ("sans-serif", 25))
        .margin(20)
        .build_cartesian_2d(0..8i32, 0..8i32)?;
    chart.configure_mesh().disable_axes().draw()?;

    for (i, row) in mat.iter().enumerate() {
        for (j, &val) in row.iter().enumerate() {
            let color = RGBColor(
                (255.0 * val) as u8,          // R
                (255.0 * (1.0 - val)) as u8,  // B/G 反比
                0,
            );
            chart.draw_series(std::iter::once(Rectangle::new(
                [(j as i32, i as i32), (j as i32+1, i as i32+1)],
                color.filled(),
            )))?;
        }
    }
    Ok(())
}
```

---

## 34.6 双坐标系与柱状图 (可略读掌握 API 形态)

多系列对比、误差条是论文高频。plotters 支持副刻度与二次 y 坐标系：

```rust
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("dual_axis.png", (900, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let x_range = 0f64..10f64;
    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(35)
        .y_label_area_size(45)
        .right_y_label_area_size(45)                          // 副轴要留宽度
        .margin(10)
        .caption("双 Y 轴", ("sans-serif", 28))
        .build_cartesian_2d(x_range.clone(), 0f64..10f64)?    // 主轴（左）
        .set_secondary_coord(x_range, -1f64..1f64);           // 副轴（右）

    chart.configure_mesh().y_desc("左轴：增长量").draw()?;
    chart.configure_secondary_axes().y_desc("右轴：相关系数").draw()?;

    // 主轴系列
    chart
        .draw_series(LineSeries::new(
            (0..=100).map(|i| { let x = i as f64 / 10.0; (x, x) }),
            &BLUE,
        ))?
        .label("y = x")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

    // 副轴系列：注意是 draw_secondary_series
    chart
        .draw_secondary_series(LineSeries::new(
            (0..=100).map(|i| { let x = i as f64 / 10.0; (x, x.sin()) }),
            &RED,
        ))?
        .label("y = sin x")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));

    chart.configure_series_labels().draw()?;
    root.present()?;      // BitMapBackend 必须 present() 才真正落盘
    Ok(())
}
```

柱状图没有专门的 Bar 类型，就是**一串宽度固定的 `Rectangle`**：

```rust
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = SVGBackend::new("bars.svg", (800, 500)).into_drawing_area();
    root.fill(&WHITE)?;
    let data = [3.2f64, 5.8, 4.1, 7.6, 2.9];

    let mut chart = ChartBuilder::on(&root)
        .caption("分组对比", ("sans-serif", 26))
        .margin(20)
        .x_label_area_size(35)
        .y_label_area_size(45)
        .build_cartesian_2d(0f64..5f64, 0f64..8f64)?;
    chart.configure_mesh().draw()?;

    chart.draw_series(data.iter().enumerate().map(|(i, &h)| {
        Rectangle::new([(i as f64, 0.0), (i as f64 + 0.8, h)], BLUE.mix(0.4).filled())   // mix 来自 Color trait（prelude 已引入）
    }))?;
    root.present()?;
    Ok(())
}
```

> 记住 plotters 的模型：**图表 = 坐标系 + mesh + 一个或多个 series**。三种基本 series（`LineSeries` / `Circle` 等点元素 / `Rectangle`）足够覆盖 90% 论文图。双轴的关键只有两步：`build_cartesian_2d(...).set_secondary_coord(...)` 接坐标，数据用 `draw_secondary_series` 画。

---

## 🎯 本章实战 + 验收标准

**任务：出一张"论文级"的组合图**

1. 数据：x∈[0,10]，y₁=exp(x/3)，y₂=cos(x)。
2. 画一张 800x600 的 SVG：y₁ 红线虚线 + y₂ 蓝点折线，带图例。
3. 加标题、坐标轴标签、网格。
4. 另存为 PNG（保证两格式都能出）。

**扩展**
1. 把第 32 章的 PCA 投影结果画成 2D 散点图。
2. 画分组柱状图（3 组 x 5 条）。
3. 用 PDFBackend 导出（拉大缩放验证矢量）。

**验收标准**
1. `ChartBuilder` + `build_cartesian_2d` 流程牢记。
2. `LineSeries` / `Circle` / `Rectangle` 三种元素。
3. 图例 + 标题 + mesh 配置。
4. SVG/PNG 双输出。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 中文标题乱码 | 图里变方块 | 指定中文字体（字体文件路径）或用英文 |
| 范围写反/过小 | 点画不进去 | 留 margin（加减 0.1） |
| 不同后端 | 行为一致但格式限制 | 注意 SVG/PDF 不支持位图滤镜 |
| 忘记 fill root | 黑底 | 先 `root.fill(&WHITE)?` |
| 大图慢 | 大量 draw_series | 合理采样/精简点 |

---

## 本章小结

- plotters 三件套：坐标系（ChartBuilder）+ mesh + series。
- 矢量后端（SVG/PDF）→ 论文排版；位图（PNG）→ 屏幕预览。
- 折线/散点/热力/柱状 = LineSeries/Circle/Rectangle 组合。
- 配合 ndarray + nalgebra + rayon，一套完整科学计算流水线成型。

**进阶阅读**
- plotters 官方 examples（大量现成模板）

---

## 📁 本章可运行样例索引（temple/ch34）

本章共 2 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch34 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `line_svg.rs` | 一条学术曲线 + 图例 + 网格（SVG 矢量输出） | `cargo run -p ch34 --bin line_svg` |
| `scatter_heatmap.rs` | 散点+回归线（SVG）与热力图（PNG）两个后端 | `cargo run -p ch34 --bin scatter_heatmap` |


## ✅ 本章自测

1. SVG 后端为什么适合论文？（→34.3）
2. 网格与图例怎么开？（→34.3）
3. 三类最基本 series 分别是什么？（→34.6）
4. 中文乱码如何处理？（→ 本章「常见陷阱速查」）