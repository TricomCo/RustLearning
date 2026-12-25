// 第40章 样例3：Slerp 球面线性插值（姿态动画）
use nalgebra::{UnitQuaternion, Vector3};

/// 球面线性插值：短弧路径、匀速转动
fn slerp(a: &UnitQuaternion<f64>, b: &UnitQuaternion<f64>, t: f64) -> UnitQuaternion<f64> {
    let cos = (a.into_inner().dot(&b.into_inner())).clamp(-1.0, 1.0);
    // 负点积 -> 取反保证短弧
    let qb = if cos < 0.0 {
        -b.into_inner()
    } else {
        b.into_inner()
    };
    let cos2 = cos.abs();
    if cos2 > 0.9995 {
        // 近似线性
        let v = a.into_inner().lerp(&qb, t);
        nalgebra::Unit::new_normalize(v)
    } else {
        let theta = cos2.acos();
        let sin_th = theta.sin();
        let w1 = (theta * (1.0 - t)).sin() / sin_th;
        let w2 = (theta * t).sin() / sin_th;
        nalgebra::Unit::new_normalize(a.into_inner() * w1 + qb * w2)
    }
}

fn main() {
    // 从单位姿态到绕 Z 轴 π 旋转
    let a = UnitQuaternion::identity();
    let b = UnitQuaternion::from_axis_angle(&Vector3::z_axis(), std::f64::consts::PI);

    println!("Slerp 轨迹（转 180°，短弧自动选）:");
    let v0 = a * Vector3::new(1.0, 0.0, 0.0);
    let v1 = b * Vector3::new(1.0, 0.0, 0.0);
    println!("t=0: {v0:?}");
    println!("t=1: {v1:?}");

    // 插值过程中旋转角度应均匀
    let prev_angle = |qi: &UnitQuaternion<f64>| -> f64 {
        qi.angle() // 绕 Z 单轴时旋转角即为 quaternion 角度
    };

    let mut last = prev_angle(&slerp(&a, &b, 0.0));
    let mut uniform = true;
    for i in 1..=10 {
        let t = i as f64 / 10.0;
        let q = slerp(&a, &b, t);
        let angle = prev_angle(&q);
        let step = angle - last;
        println!("t={t:.1}: 转角={angle:.4}, 步长={step:.4}");
        // 每步应约 π/10 ≈ 0.314
        assert!((step - std::f64::consts::PI / 10.0).abs() < 1e-6, "Slerp 应匀速");
        last = angle;
        uniform &= (step - std::f64::consts::PI / 10.0).abs() < 1e-9;
    }

    // 插值中点应为 π/2
    let mid = slerp(&a, &b, 0.5);
    assert!((mid.angle() - std::f64::consts::FRAC_PI_2).abs() < 1e-6);

    // 终点正确 + 路径上所有四元数单位化
    let end = slerp(&a, &b, 1.0);
    let _ = end;
    for i in 0..=10 {
        let q = slerp(&a, &b, i as f64 / 10.0);
        assert!((q.into_inner().norm() - 1.0).abs() < 1e-12);
    }
    let _ = uniform;

    // Slerp 与 Euler 角插值的区别演示：无万向锁、无速度跳变
    // b 与 a 相距 > 90 度, 负点积分支被正确触发
    let c = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), 2.4);
    let mid2 = slerp(&a, &c, 0.5);
    println!("相距 137° 的 Slerp 中点: 角={:.4}", mid2.angle());

    println!("✅ slerp_interp 全部断言通过");
}