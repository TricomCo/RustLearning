//! 样例：make_shape —— impl Trait 不能多分支返回不同型（第 14.4.1 节 E0308 教学）
//! 运行：cargo run -p ch14 --bin make_shape
//! 演示：同名 impl Trait 返回不同具体类型会编译失败，改为 Box<dyn Shape> 成功。

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle { r: f64 }
struct Square { side: f64 }

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

// 错误示范（编译失败，见文档 14.4.1）：
// fn make_shape_bad(kind: &str) -> impl Shape {
//     if kind == "circle" { Circle { r: 1.0 } } else { Square { side: 1.0 } }
// }

// 正确解法：Box<dyn Shape> 支持异构返回
fn make_shape_boxed(kind: &str) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle { r: 2.0 }),
        _ => Box::new(Square { side: 3.0 }),
    }
}

fn main() {
    let a = make_shape_boxed("circle");
    assert_eq!(a.name(), "circle");
    assert!((a.area() - std::f64::consts::PI * 4.0).abs() < 1e-9);

    let b = make_shape_boxed("square");
    assert_eq!(b.name(), "square");
    assert_eq!(b.area(), 9.0);

    println!("make_shape 样例运行通过");
}