//! 样例：泛型函数 —— 与类型无关的复用（第 12.1 节）
//! 运行：cargo run -p ch12 --bin generic_fn

// 从"只用 &[i32]"的写法升级为泛型写法
fn largest_i32(numbers: &[i32]) -> i32 {
    let mut max = numbers[0];
    for x in numbers.iter().skip(1) {
        if x > &max {
            max = *x;
        }
    }
    max
}

// 泛型版：T: PartialOrd 才能比大小
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    // 泛型函数在具体类型上工作
    let n = [1, 9, 4, 7];
    assert_eq!(largest(&n), &9);
    let s = ["a", "z", "m"];
    assert_eq!(largest(&s), &"z");
    let f = [1.5_f64, 0.3, 9.9];
    assert_eq!(largest(&f), &9.9);

    // 对比：非泛型版只能用于 i32
    assert_eq!(largest_i32(&n), 9);

    // 泛型函数返回较大者
    assert_eq!(max_of(100, 42), 100);
    assert_eq!(max_of("b", "a"), "b");

    println!("generic_fn 样例运行通过");
}

fn max_of<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}