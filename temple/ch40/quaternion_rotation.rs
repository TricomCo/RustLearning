// 第40章 样例1：四元数旋转 / 互转 / 归一化 / 正交性验证
use nalgebra::{Rotation3, UnitQuaternion, Vector3};

fn main() {
    // 绕 Z 轴旋转 π/2
    let q = UnitQuaternion::from_axis_angle(&Vector3::z_axis(), std::f64::consts::FRAC_PI_2);
    let v = Vector3::new(1.0, 0.0, 0.0);
    let v1 = q * v;
    println!("旋转后: {v1:?}");
    assert!((v1 - Vector3::new(0.0, 1.0, 0.0)).norm() < 1e-9);

    // 与旋转矩阵互转（往返一致）
    let r: Rotation3<f64> = q.to_rotation_matrix();
    let q_back = UnitQuaternion::from_rotation_matrix(&r);
    let diff = (q.into_inner() - q_back.into_inner()).norm();
    println!("q<->R 互转误差 = {diff:.1e}");
    assert!(diff < 1e-12);

    // 旋转矩阵正交性: R^T R = I
    let rmat = q.to_rotation_matrix().into_inner();
    let rt_inv = rmat.transpose() * rmat;
    assert!((rt_inv - nalgebra::Matrix3::<f64>::identity()).norm() < 1e-12);
    assert!((rmat.determinant() - 1.0).abs() < 1e-12); // det=+1

    // 四元数未归一化→利用 normalize 防漂移
    let raw = q.into_inner() * 1.0000001; // 模拟数值漂移
    let _ = raw;
    // 漂移前后旋转行为仍正确（小漂移影响微小）
    let v2 = nalgebra::Unit::new_normalize(raw) * v;
    assert!((v2 - Vector3::new(0.0, 1.0, 0.0)).norm() < 1e-5);

    // 显式演示 normalize API（生产每步调用防漂移）
    let q_scaled = UnitQuaternion::new_normalize(q.into_inner() * 0.9);
    assert!((q_scaled.into_inner().norm() - 1.0).abs() < 1e-12);

    // 连续多轴旋转：无万向锁（欧拉角的灾难对应场景）
    let qx = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.4);
    let qy = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), 0.7);
    let qz = UnitQuaternion::from_axis_angle(&Vector3::z_axis(), 0.3);
    // X-Y-Z 顺序组合
    let q_combined = qx * qy * qz;
    let v3: Vector3<f64> = q_combined * Vector3::new(1.0, 0.0, 0.0);
    println!("组合旋转 x -> {v3:?}");
    // 组合旋转仍保持模长
    assert!((v3.norm() - 1.0f64).abs() < 1e-12);

    // 逆旋转还原
    let back = q_combined.inverse() * v3;
    assert!((back - Vector3::new(1.0, 0.0, 0.0)).norm() < 1e-9);

    println!("✅ quaternion_rotation 全部断言通过");
}