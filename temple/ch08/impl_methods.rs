//! 样例：impl 块 —— 方法（&self / &mut self / self）与关联函数（第 8.2 节）
//! 运行：cargo run -p ch08 --bin impl_methods

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // 方法：&self 只读借用
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // 方法：&mut self 可变借用
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    // 关联函数（类似静态方法）：不依赖实例，用 :: 调用
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    // self 消费形态：可以转成 String 之类
    fn description(self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

fn main() {
    let mut r = Rectangle {
        width: 3,
        height: 4,
    };
    assert_eq!(r.area(), 12);

    r.scale(2);
    assert_eq!(r.area(), 48);

    let sq = Rectangle::square(5); // 关联函数 :: 调用
    assert_eq!(sq.area(), 25);

    let big = Rectangle::square(10);
    assert!(big.can_hold(&sq));

    // self 消费：调用后 r 被移动，无法再使用
    let desc = r.description();
    assert_eq!(desc, "6x8");

    println!("impl_methods 样例运行通过");
}