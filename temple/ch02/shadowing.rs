//! 样例：遮蔽 shadowing vs mut（第 2.5.2 节）
//! 运行：cargo run -p ch02 --bin shadowing

fn main() {
    // ── mut：修改同一个变量，类型必须不变 ──
    let mut m = 5;
    m += 1;
    assert_eq!(m, 6);

    // ── shadowing：创建新绑定，旧值被遮住，类型可换 ──
    let n = 5;          // i32
    let n = n + 1;      // 还是 i32，=6
    assert_eq!(n, 6);
    let n = "hello";    // 类型直接换成 &str！
    assert_eq!(n, "hello");

    // ── 块作用域结束后遮蔽失效 ──
    let y = 10;
    {
        let y = 100;    // 块内遮蔽
        assert_eq!(y, 100);
    }
    assert_eq!(y, 10);  // 块外仍是外层绑定

    // ── 经典用途：先把备份存一下，再遮蔽复用名字 ──
    let text = String::from("h");
    let bytes = text.len();
    let text = String::from("hello");
    assert_eq!(bytes, 1);
    assert_eq!(text, "hello");

    // ── 反例：没有 mut 却想改成值 → 编译错误（第 2.1.1 节）──
    // let x = 5;
    // x = 6;            // ERROR: cannot assign twice to immutable variable

    println!("shadowing 样例运行通过");
}