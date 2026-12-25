//! 样例：静态多态 vs 动态多态（第 14.1 节）
//! 运行：cargo run -p ch14 --bin static_vs_dynamic

trait Shape {
    fn area(&self) -> f64;
}

struct Circle { r: f64 }
struct Square { side: f64 }

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

// 静态多态：编译期单态化
fn area_static<T: Shape>(s: &T) -> f64 {
    s.area()
}

// 动态多态：运行期 vtable 分发
fn area_dyn(s: &dyn Shape) -> f64 {
    s.area()
}

// 异构集合：只有 dyn 做得到
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let c = Circle { r: 2.0 };
    let s = Square { side: 3.0 };

    // 静态分发（零成本）
    assert!((area_static(&c) - std::f64::consts::PI * 4.0).abs() < 1e-9);
    assert_eq!(area_static(&s), 9.0);

    // 动态分发（同接口）
    assert!((area_dyn(&c) - std::f64::consts::PI * 4.0).abs() < 1e-9);
    assert_eq!(area_dyn(&s), 9.0);

    // 异构列表：Vec<Box<dyn Shape>>
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(c), Box::new(s)];
    assert!((total_area(&shapes) - (std::f64::consts::PI * 4.0 + 9.0)).abs() < 1e-9);

    println!("static_vs_dynamic 样例运行通过");
}