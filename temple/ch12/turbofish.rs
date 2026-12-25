//! 样例：turbofish ::<> —— 显式指定类型（第 12.2 节）
//! 运行：cargo run -p ch12 --bin turbofish

fn main() {
    // 类型标注方式
    let v: Vec<f64> = (0..10).map(|x| x as f64).collect();
    assert_eq!(v.len(), 10);

    // turbofish 方式：collect::<Vec<f64>>()
    let v2 = (0..10).map(|x| x as f64).collect::<Vec<f64>>();
    assert_eq!(v2, v);

    // parse 常用 turbofish
    let n = "42".parse::<i32>().unwrap();
    assert_eq!(n, 42);
    let u: u8 = "200".parse().unwrap(); // 或用类型标注
    assert_eq!(u, 200);

    // 无法推断时需要 turbofish
    let sum = (0..5).into_iter().sum::<i32>();
    assert_eq!(sum, 10);

    // 泛型函数的 turbofish（极少用，可读性考量）
    fn take<T>(x: T) -> T {
        x
    }
    let s = take::<&str>("hello");
    assert_eq!(s, "hello");

    println!("turbofish 样例运行通过");
}