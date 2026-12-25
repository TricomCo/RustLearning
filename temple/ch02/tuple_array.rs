//! 样例：元组与数组（第 2.4 节）
//! 运行：cargo run -p ch02 --bin tuple_array

fn main() {
    // ── 元组 tuple：可装不同类型，长度固定 ──
    let tup: (i32, f64, char) = (500, 6.4, 'a');
    let (x, y, _z) = tup;        // 解构
    assert_eq!(x, 500);
    assert!((y - 6.4).abs() < 1e-9);
    assert_eq!(tup.0, 500);      // 点号索引
    assert_eq!(tup.2, 'a');

    // ── 数组 array：同类型、长度固定、栈上 ──
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let b = [0; 100];            // 100 个 0
    let mut sum = 0;
    for v in a {
        sum += v;
    }
    assert_eq!(sum, 15);
    assert_eq!(b.len(), 100);
    assert_eq!(a[2], 3);

    // 越界：编译期已知越界直接报错；运行时用 .get 安全访问
    assert_eq!(a.get(10), None); // 不 panic，返回 None
    // let bad = a[10];          // ERROR/panic: index out of bounds

    // 数组元素 Copy；数组整体也是 Copy（定长）
    let a2 = a;
    assert_eq!(a2[0] + a[0], 2); // a 仍可用

    println!("tuple_array 样例运行通过");
}