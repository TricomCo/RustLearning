//! 样例：Copy 类型 vs Move 类型（第 5.2.3 / 5.3 节）
//! 运行：cargo run -p ch05 --bin copy_vs_move

fn main() {
    // ── Copy 类型：赋值即复制，a 仍可用 ──
    let a = 5;
    let b = a;
    assert_eq!(a, 5);   // ✅ 还能用
    assert_eq!(b, 5);

    let f1 = std::f64::consts::E;
    let f2 = f1;
    assert_eq!(f1, f2); // ✅ Copy

    let t = (1, 2.0);   // 仅含 Copy 元素的元组也是 Copy
    let t2 = t;
    assert_eq!(t.0, 1);
    assert_eq!(t2.0, t.0);
    assert_eq!(t2.1, t.1);

    let arr = [1, 2, 3]; // 仅含 Copy 的数组
    let arr2 = arr;
    assert_eq!(arr[0] + arr2[0], 2);

    // ── Move 类型：赋值=转移所有权，s1 立即失效 ──
    let s1 = String::from("hello");
    let s2 = s1;         // move!
    assert_eq!(s2, "hello");
    // 被移动后 s1 不再可用。若解开下一行注释：
    // println!("{s1}");  // ❌ 编译错误: use of moved value: s1

    // ── 显式深拷贝 clone：两个独立所有者 ──
    let s1 = String::from("hello");
    let s2 = s1.clone();
    assert_eq!(s1, "hello"); // ✅ 都可用
    assert_eq!(s2, "hello");

    // 含 String 的元组 -> 整个元组 Move
    let tuple = (String::from("a"), 1i32);
    let t2 = tuple;
    assert_eq!(t2.1, 1);
    // println!("{}", tuple.0); // ❌ tuple 已移动

    println!("copy_vs_move 样例运行通过");
}