//! 样例：函数定义 · 参数 · 返回值（第 3.1 节）
//! 运行：cargo run -p ch03 --bin functions

fn main() {
    // 空返回 ()：greet 没有 -> 返回类型，等价 void
    greet("小明");

    // 返回值：最后一行无分号的表达式
    let n = add(3, 4);
    assert_eq!(n, 7);

    // 提前返回：return 关键字只用于提前退出
    let r = classify(10);
    assert_eq!(r, ">=10");
    let r2 = classify(3);
    assert_eq!(r2, "<10");

    // 多参数 + 类型标注（参数必须写类型）
    let area = rect_area(3u32, 4u32);
    assert_eq!(area, 12);

    println!("functions 样例运行通过");
}

fn greet(name: &str) {
    println!("你好, {name}");
}

fn add(a: i32, b: i32) -> i32 {
    a + b // ✅ 最后一个表达式 = 返回值，无 return
}

fn classify(n: i32) -> &'static str {
    if n >= 10 {
        return ">=10"; // 提前返回
    }
    "<10" // 正常路径：最后表达式
}

fn rect_area(w: u32, h: u32) -> u32 {
    w * h
}