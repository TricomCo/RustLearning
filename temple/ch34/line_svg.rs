// 第34章 样例1：一条学术曲线 + 图例 + 网格（SVG 矢量输出）
use plotters::prelude::*;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // 输出到系统临时目录（自动化测试不污染样例仓库）
    let pid = std::process::id();
    let out = std::env::temp_dir().join(format!("ch34_line_{pid}.svg"));
    let root = SVGBackend::new(&out, (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    // 坐标系：横轴 0~6.28，纵轴 -1.2~1.2
    let mut chart = ChartBuilder::on(&root)
        .caption("y = sin(x) 与 y = cos(x)", ("sans-serif", 26))
        .margin(30)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(0f64..std::f64::consts::TAU, -1.2f64..1.2f64)?;
    // 网格 + 坐标轴
    chart.configure_mesh().draw()?;

    // 红线 sin(x)：用 LineSeries
    chart
        .draw_series(LineSeries::new(
            (0..=628).map(|i| {
                let x = i as f64 / 100.0;
                (x, x.sin())
            }),
            &RED,
        ))?
        .label("sin(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 25, y)], RED));

    // 蓝点 cos(x)：用 Circle 序列
    chart
        .draw_series((0..=628).step_by(25).map(|i| {
            let x = i as f64 / 100.0;
            Circle::new((x, x.cos()), 3, BLUE.filled())
        }))?
        .label("cos(x)")
        .legend(|(x, y)| Circle::new((x + 12, y), 3, BLUE.filled()));

    // 图例边框
    chart.configure_series_labels().border_style(BLACK).draw()?;

    // flush 确保后端真正写出（惰性写成文件）
    root.present()?;

    // 验证 SVG 文件确实写出来了（论文排版用）
    let sz = std::fs::metadata(&out)?.len();
    println!("已生成 SVG: {}（{} 字节）", out.display(), sz);
    assert!(sz > 1000, "SVG 应有实质内容");

    // 保留文件供人工查看，不删除（进销存等论文写作常用）
    println!("✅ line_svg 全部断言通过");
    Ok(())
}