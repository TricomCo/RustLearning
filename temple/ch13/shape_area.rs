//! 样例：实战 —— Shape trait + derive + 泛型面积和（第 13 章实战任务）
//! 运行：cargo run -p ch13 --bin shape_area

use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
struct Circle { r: f64 }
#[derive(Debug, Clone, PartialEq)]
struct Square { side: f64 }
#[derive(Debug, Clone, PartialEq)]
struct Rectangle { w: f64, h: f64 }

trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String;
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.r * self.r
    }
    fn describe(&self) -> String {
        format!("半径{r:.1}的圆", r = self.r)
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn describe(&self) -> String {
        format!("边长{:.1}的正方形", self.side)
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn describe(&self) -> String {
        format!("{:.1}x{:.1}的矩形", self.w, self.h)
    }
}

// 泛型函数：对同质切片求和
fn area_sum<T: Shape>(shapes: &[T]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// 对异构集合求和：用枚举 + 分发（避开 trait 对象，也可看 ch14）
enum AnyShape {
    C(Circle),
    S(Square),
    R(Rectangle),
}

impl AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::C(c) => c.area(),
            AnyShape::S(s) => s.area(),
            AnyShape::R(r) => r.area(),
        }
    }
    fn describe(&self) -> String {
        match self {
            AnyShape::C(c) => c.describe(),
            AnyShape::S(s) => s.describe(),
            AnyShape::R(r) => r.describe(),
        }
    }
}

fn main() {
    let c = Circle { r: 2.0 };
    assert!((c.area() - PI * 4.0).abs() < 1e-9);
    assert_eq!(c.describe(), "半径2.0的圆");

    let s = Square { side: 3.0 };
    assert_eq!(s.area(), 9.0);

    let r = Rectangle { w: 2.0, h: 5.0 };
    assert_eq!(r.area(), 10.0);

    // 同质集合：泛型函数
    let sum = area_sum(&[Circle { r: 1.0 }, Circle { r: 2.0 }]);
    assert!((sum - PI * 5.0).abs() < 1e-9);

    // 异构集合：枚举分发
    let all = [AnyShape::C(c), AnyShape::S(s), AnyShape::R(r)];
    let total: f64 = all.iter().map(|x| x.area()).sum();
    assert!((total - (PI * 4.0 + 9.0 + 10.0)).abs() < 1e-9);

    // describe 分发演示（解决"不同形状各说各话"）
    let descs: Vec<String> = all.iter().map(|x| x.describe()).collect();
    assert_eq!(descs[0], "半径2.0的圆");
    assert_eq!(descs[1], "边长3.0的正方形");
    assert_eq!(descs[2], "2.0x5.0的矩形");

    println!("shape_area 样例运行通过");
}