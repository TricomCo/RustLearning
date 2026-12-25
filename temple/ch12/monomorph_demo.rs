//! 样例：单态化 —— 泛型零成本的原因（第 12.3 节）
//! 运行：cargo run -p ch12 --bin monomorph_demo
//! 说明：语义演示；第 12.3 节表格对比请查阅书稿。
//! 额外：编译后可用 cargo bloat 等观察代码体积。

fn identity<T>(x: T) -> T {
    x
}

fn main() {
    // identity 会按用到的每个具体类型展开：
    // identity_i32 / identity_f64 / identity_str
    let a = identity(42_i32);
    let b = identity(3.5_f64);
    let c = identity("hello");

    assert_eq!(a, 42);
    assert!(b > 3.0);
    assert_eq!(c, "hello");

    // 常量直接用 f64::consts，避免近似字面量
    let pi = identity(std::f64::consts::PI);
    assert!(pi > 3.0);
    assert!(pi < 4.0);

    // 两层泛型嵌套：Vec<i32> 与 Vec<String> 各自展开
    let nums: Vec<i32> = vec![1, 2, 3];
    let strs: Vec<String> = vec![String::from("a"), String::from("b")];

    assert_eq!(nums.into_iter().sum::<i32>(), 6);
    assert_eq!(strs.concat(), "ab");

    println!("monomorph_demo 样例运行通过");
}