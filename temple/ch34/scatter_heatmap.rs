// 第34章 样例2：散点+回归线（SVG）与热力图（PNG）两个后端
use nalgebra::{DMatrix, DVector};
use plotters::prelude::*;
use std::error::Error;

/// SVD 伪逆最小二乘（第32章武器）
fn linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len();
    let x = DMatrix::from_fn(n, 2, |r, c| if c == 0 { 1.0 } else { xs[r] });
    let y = DVector::from_column_slice(ys);
    let svd = x.svd(true, true);
    let pinv = svd.pseudo_inverse(1e-12).unwrap();
    let beta = &pinv * &y;
    (beta[0], beta[1])
}

fn main() -> Result<(), Box<dyn Error>> {
    let pid = std::process::id();

    // ---- SVG：散点 + 回归线 ----
    let xs: Vec<f64> = (0..30).map(|i| i as f64 * 0.1).collect();
    let ys: Vec<f64> = xs
        .iter()
        .map(|&x| 0.5 + 2.0 * x + (x * 3.7).sin() * 0.05)
        .collect();
    let (b0, b1) = linear_fit(&xs, &ys);
    println!("回归: 截距 b0={b0:.4}, 斜率 b1={b1:.4}");
    assert!((b0 - 0.5).abs() < 0.15, "b0 偏差大: {b0}");
    assert!((b1 - 2.0).abs() < 0.15, "b1 偏差大: {b1}");

    let svg_path = std::env::temp_dir().join(format!("ch34_scatter_{pid}.svg"));
    let root = SVGBackend::new(&svg_path, (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;
    let x_max = xs.iter().cloned().fold(f64::MIN, f64::max);
    let y_max = ys.iter().cloned().fold(f64::MIN, f64::max);
    let mut chart = ChartBuilder::on(&root)
        .caption("数据点 + 回归直线", ("sans-serif", 24))
        .margin(30)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(-0.1..x_max + 0.1, -0.5..y_max + 0.5)?;
    chart.configure_mesh().draw()?;
    chart.draw_series(
        xs.iter()
            .zip(ys.iter())
            .map(|(&x, &y)| Circle::new((x, y), 4, BLUE.filled())),
    )?;
    chart.draw_series(LineSeries::new(
        [(0.0_f64, b0), (x_max, b0 + b1 * x_max)],
        &RED,
    ))?;
    // flush 确保后端真正写出
    root.present()?;
    let svg_len = std::fs::metadata(&svg_path)?.len();
    println!("散点图 SVG {} 字节", svg_len);
    assert!(svg_len > 500);

    // ---- PNG：8x8 热力图（确定性伪随机，可复现） ----
    let png_path = std::env::temp_dir().join(format!("ch34_heatmap_{pid}.png"));
    let root2 = BitMapBackend::new(&png_path, (480, 480)).into_drawing_area();
    root2.fill(&WHITE)?;
    // 确定性值: f(i,j) = ((i*7 + j*3) % 9) / 9.0
    let mat: Vec<Vec<f64>> = (0..8)
        .map(|i| (0..8).map(|j| ((i * 7 + j * 3) % 9) as f64 / 9.0).collect())
        .collect();
    let mut chart2 = ChartBuilder::on(&root2)
        .caption("热力图（示例）", ("sans-serif", 20))
        .margin(15)
        .build_cartesian_2d(0..8i32, 0..8i32)?;
    chart2.configure_mesh().disable_axes().draw()?;
    for (i, row) in mat.iter().enumerate() {
        for (j, &val) in row.iter().enumerate() {
            // 红热 / 蓝冷 双色映射
            let color = if val > 0.5 {
                RGBColor(255, (255.0 * (1.0 - val) * 2.0) as u8, 0)
            } else {
                RGBColor(0, (255.0 * 2.0 * val) as u8, 255)
            };
            chart2.draw_series(std::iter::once(Rectangle::new(
                [(j as i32, i as i32), (j as i32 + 1, i as i32 + 1)],
                color.filled(),
            )))?;
        }
    }
    root2.present()?;
    let png_len = std::fs::metadata(&png_path)?.len();
    println!("热力图 PNG {} 字节", png_len);
    assert!(png_len > 1000, "PNG 应为完整位图");

    std::fs::remove_file(&svg_path)?;
    std::fs::remove_file(&png_path)?;
    println!("✅ scatter_heatmap 全部断言通过");
    Ok(())
}