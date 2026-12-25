//! 样例：浮点数 · 布尔 · 字符（第 2.3 节）
//! 运行：cargo run -p ch02 --bin float_bool_char

fn main() {
    // ── 浮点：默认 f64；NaN 不等于任何值 ──
    let _pi: f64 = std::f64::consts::PI;
    let _speed: f32 = 3.0;        // 单精度省内存
    let nan = f64::NAN;
    assert!(nan.is_nan());        // NaN 甚至不等于自身，只能 is_nan() 判断
    assert!(!0.0_f64.is_nan());

    // 0.1 + 0.2 != 0.3（经典浮点误差），用容差比较
    assert!((0.1_f64 + 0.2_f64 - 0.3_f64).abs() > 1e-17);
    assert!((0.1_f64 + 0.2_f64 - 0.3_f64).abs() < 1e-9);

    // as 截断（无四舍五入，仅仅截断）
    assert_eq!(1.9_f64 as i32, 1);
    assert_eq!((-1.9_f64) as i32, -1);

    // ── 布尔与短路求值 ──
    let done = true;
    let t: bool = false;
    assert!(done && true);
    assert!(!t);
    // && / || 短路：左边已定型则右边不执行（explode 不会被调用）
    let short = false && explode();
    let short2 = true || explode();
    assert!(!short && short2);

    // ── 字符 char：4 字节 Unicode 标量，区别于字符串 ──
    let c = 'A';
    let cn = '中';                // 4 字节
    let emoji = '❤';
    assert_eq!(std::mem::size_of::<char>(), 4);
    assert_eq!(c as u8, 65);      // char 转 ascii 码
    assert_eq!(cn.to_string().len(), 3); // char "中" 的 UTF-8 编码是 3 字节
    assert_eq!(emoji, '\u{2764}');
    let byte_a = b'A';            // b'A' 是 u8，仅 ASCII
    assert_eq!(byte_a, 65u8);

    println!("float_bool_char 样例运行通过");
}

fn explode() -> bool {
    panic!("短路失败：这个函数不应被调用")
}