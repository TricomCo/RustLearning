//! 样例：闭包三种捕获方式 —— Fn / FnMut / FnOnce（第 11.3 节）
//! 运行：cargo run -p ch11 --bin closure_capture

fn main() {
    // 闭包基本形态
    let add_one = |x: i32| x + 1;
    assert_eq!(add_one(5), 6);
    let add_typed = |x: i32| -> i32 { x + 2 };
    assert_eq!(add_typed(5), 7);

    // Fn：只读借用捕获
    let name = String::from("小明");
    let print_name = || name.len();
    assert_eq!(print_name(), 6);
    assert_eq!(name.len(), 6); // ✅ 外部仍可用

    // FnMut：可变借用捕获（需要 let mut）
    let mut count = 0;
    let mut increment = || {
        count += 1;
    };
    increment();
    increment();
    assert_eq!(count, 2);

    // FnOnce：move 捕获，只能调用一次
    let s = String::from("hello");
    let consume = move || s.len();
    assert_eq!(consume(), 5);
    // consume(); // ❌ 第二次报错（已被 move）

    // 泛型函数接受闭包：按需要的能力约束
    fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
        f(f(x))
    }
    assert_eq!(apply_twice(|x: i32| x * 2, 5), 20);

    fn consume_once<F: FnOnce() -> i32>(f: F) -> i32 {
        f()
    }
    assert_eq!(consume_once(move || 42), 42);

    println!("closure_capture 样例运行通过");
}