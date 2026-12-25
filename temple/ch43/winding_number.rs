// 第43章 样例1：绕数（Winding Number）= 圆的映射度（Degree）
/// 2D 闭合曲线 (x(t), y(t)) 绕原点的绕数
/// 公式：总角度变化 / 2π；角度变化用 atan2 差分累加
fn winding_number(samples: &[(f64, f64)]) -> i32 {
    let n = samples.len();
    let mut angle = 0.0;
    for i in 0..n {
        let (x0, y0) = samples[i];
        let (x1, y1) = samples[(i + 1) % n];
        // 从 θ_i 到 θ_{i+1} 的符号化最小旋转
        let th0 = y0.atan2(x0);
        let th1 = y1.atan2(x1);
        let mut d = th1 - th0;
        // 标准化到 (-π, π]：不跨越原点正方向，排除 2π 歧义
        while d > std::f64::consts::PI {
            d -= std::f64::consts::TAU;
        }
        while d <= -std::f64::consts::PI {
            d += std::f64::consts::TAU;
        }
        angle += d;
    }
    (angle / std::f64::consts::TAU).round() as i32
}

/// 生成单位圆采样，sign=1 逆时针、sign=-1 顺时针（负号作用在参数 t 上才能真正反转方向）
fn circle_points(m: usize, sign: i32, turns: i32) -> Vec<(f64, f64)> {
    (0..m)
        .map(|i| {
            let t = i as f64 * std::f64::consts::TAU * turns as f64 / m as f64;
            let s = sign as f64;
            ((s * t).cos(), (s * t).sin())
        })
        .collect()
}

fn main() {
    // 1. 逆时针单位圆 => 绕数 +1
    let circle = circle_points(360, 1, 1);
    let w = winding_number(&circle);
    println!("圆(逆时针) 绕数 = {w}");
    assert_eq!(w, 1);

    // 2. 顺时针圆 => 绕数 -1（方向决定符号）
    let cw = winding_number(&circle_points(360, -1, 1));
    println!("圆(顺时针) 绕数 = {cw}");
    assert_eq!(cw, -1);

    // 3. 两圈曲线 => 绕数 +2
    let two = winding_number(&circle_points(720, 1, 2));
    println!("两圈曲线 绕数 = {two}");
    assert_eq!(two, 2);

    // 4. 不过原点的圆（圆心在 (3,0) 半径 1）=> 绕数 0
    // 同伦等价于非绕圈曲线——度为 0
    let off: Vec<(f64, f64)> = (0..360)
        .map(|i| {
            let t = i as f64 * std::f64::consts::TAU / 360.0;
            (3.0 + t.cos(), t.sin())
        })
        .collect();
    let w0 = winding_number(&off);
    println!("不过原点圆 绕数 = {w0}");
    assert_eq!(w0, 0);

    // 5. 正方形轮廓（顶点采样）也应得 +1
    let square = vec![(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let ws = winding_number(&square);
    println!("正方形(顶点) 绕数 = {ws}");
    assert_eq!(ws, 1);

    // 6. 椭圆（香蕉形状）反向采样 => 应得 -1
    // 注意：把系数取负只是旋转 180°，方向仍是逆时针；真正反向要反转参数方向
    let ellipse: Vec<(f64, f64)> = (0..360)
        .map(|i| {
            let t = i as f64 * std::f64::consts::TAU / 360.0;
            (2.0 * t.cos(), -t.sin()) // y 取负 = 镜像翻转，实际为顺时针
        })
        .collect();
    let we = winding_number(&ellipse);
    println!("反向椭圆 绕数 = {we}");
    assert_eq!(we, -1);

    println!("✅ winding_number 全部断言通过");
}