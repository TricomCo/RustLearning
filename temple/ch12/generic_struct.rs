//! 样例：泛型结构体与方法实现（第 12.1 节）
//! 运行：cargo run -p ch12 --bin generic_struct

struct Point<T> {
    x: T,
    y: T,
}

// 对任意 T 生效的方法
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
    fn y(&self) -> &T {
        &self.y
    }
}

// 只对 Point<i32> 生效的专用方法
impl Point<i32> {
    fn int_only(&self) -> i32 {
        self.x
    }
}

// 多泛型参数
struct Pair<A, B> {
    first: A,
    second: B,
}

fn main() {
    let int_point = Point { x: 5, y: 10 };   // Point<i32>, 推断
    let float_point = Point { x: 1.5, y: 2.5 }; // Point<f64>
    assert_eq!(*int_point.x(), 5);
    assert_eq!(*float_point.y(), 2.5);
    assert_eq!(int_point.int_only(), 5);      // 只有 i32 版本有该方法

    let pair = Pair { first: 1, second: "one" };
    assert_eq!(pair.first, 1);
    assert_eq!(pair.second, "one");

    // 单态化本质：每个具体类型编译出独立代码
    let same: Point<u8> = Point { x: 1, y: 2 };
    assert_eq!(*same.x(), 1);

    println!("generic_struct 样例运行通过");
}