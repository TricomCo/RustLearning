//! 样例：trait bound —— 泛型约束的三种写法（第 13.3 节）
//! 运行：cargo run -p ch13 --bin trait_bound

use std::fmt::Display;

// 写法一：内联约束
fn largest_inline<T: PartialOrd + Clone>(v: &[T]) -> T {
    let mut largest = v[0].clone();
    for x in v {
        if x > &largest {
            largest = x.clone();
        }
    }
    largest
}

// 写法二：where 子句
fn largest_where<T>(v: &[T]) -> T
where
    T: PartialOrd + Clone,
{
    let mut largest = v[0].clone();
    for x in v {
        if x > &largest {
            largest = x.clone();
        }
    }
    largest
}

// 写法三：多泛型参数
fn show_both<T: Display, U: Display>(a: T, b: U) -> String {
    format!("{a} {b}")
}

// impl Trait 语法糖（等价于 T: Trait，但不能写复杂约束）
fn square_len(s: impl AsRef<str>) -> usize {
    s.as_ref().len() * 2
}

fn main() {
    let nums = [1, 9, 4, 7];
    assert_eq!(largest_inline(&nums), 9);
    assert_eq!(largest_where(&nums), 9);
    assert_eq!(show_both(100, "分"), "100 分");
    assert_eq!(square_len("ab"), 4);

    println!("trait_bound 样例运行通过");
}