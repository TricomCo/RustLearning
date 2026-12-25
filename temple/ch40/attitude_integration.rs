// 第40章 样例2：角速度增量积分姿态（李代数 -> 指数映射）
use nalgebra::{Unit, UnitQuaternion, Vector3};

/// 由角速度增量积分姿态: Δq = exp(ω * dt)
fn integrate_attitude(
    q: &UnitQuaternion<f64>,
    omega: &Vector3<f64>,
    dt: f64,
) -> UnitQuaternion<f64> {
    let angle = omega.norm() * dt;
    if angle < 1e-12 {
        return *q;
    }
    let axis = Unit::new_normalize(*omega);
    let dq = UnitQuaternion::from_axis_angle(&axis, angle);
    // Unit 四元数相乘仍为 Unit；用 new_normalize 再归一化消除累积漂移
    UnitQuaternion::new_normalize((dq * q).into_inner())
}

fn main() {
    // 恒角速度 ω = (0, 0, 1)，绕 Z 轴匀速自转
    let mut q = UnitQuaternion::identity();
    let omega = Vector3::new(0.0, 0.0, 1.0);
    let dt = 0.01;
    let steps = 1000; // 总时长 10s，总旋转角 10 rad

    let mut v_end = Vector3::new(1.0, 0.0, 0.0);
    for _ in 0..steps {
        q = integrate_attitude(&q, &omega, dt);
        v_end = q * Vector3::new(1.0, 0.0, 0.0);
    }
    // 总角 θ = 10 rad，理论终点 v = (cos10, sin10, 0)
    let expect = Vector3::new(10.0_f64.cos(), 10.0_f64.sin(), 0.0);
    println!("10s 后: 实际 {v_end:?} vs 理论 {expect:?}");
    assert!((v_end - expect).norm() < 1e-6, "姿态积分错误");

    // 四元数保持单位长度（数值漂移被 normalize 抑制）
    let norm_q = q.into_inner().norm();
    println!("四元数范数 = {norm_q:.12}");
    assert!((norm_q - 1.0).abs() < 1e-9);

    // 无角速度时不改变（零增量安全分支）
    let q_before = q;
    let q_after = integrate_attitude(&q_before, &Vector3::new(0.0, 0.0, 0.0), dt);
    assert_eq!(q_before, q_after);

    // 变角速度（对称陀螺 wobbling 简化）: 恒量纲 + 数值稳定性
    let mut q = UnitQuaternion::identity();
    let omega = Vector3::new(2.0, 1.0, 0.5);
    let dt = 0.001;
    let steps = 5000;
    for _ in 0..steps {
        q = integrate_attitude(&q, &omega, dt);
        // 保持单位（nalgebra 0.33 中 Unit::normalize 返回内层类型，需 new_normalize 包裹）
        q = UnitQuaternion::new_normalize(q.into_inner());
    }
    let norm2 = q.into_inner().norm();
    println!("变角速度模拟后范数 = {norm2:.12}");
    assert!((norm2 - 1.0).abs() < 1e-6);

    println!("✅ attitude_integration 全部断言通过");
}