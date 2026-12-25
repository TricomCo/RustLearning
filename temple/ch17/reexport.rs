//! 样例：重新导出 pub use —— 打造扁平友好的 API（第 17.3.3 节）
//! 运行：cargo run -p ch17 --bin reexport

mod geometry {
    pub struct Rect {
        pub w: i32,
        pub h: i32,
    }
    impl Rect {
        pub fn new(w: i32, h: i32) -> Self {
            Rect { w, h }
        }
        pub fn area(&self) -> i32 {
            self.w * self.h
        }
    }
}

// 重导出：把 geometry::Rect 提到当前 crate 顶层
pub use geometry::Rect as GeoRect;

fn main() {
    // 无需 use geometry::Rect，直接用重导出的名字
    let r = GeoRect::new(3, 4);
    assert_eq!(r.area(), 12);

    // 也仍可通过原路径访问
    let r2 = geometry::Rect::new(5, 6);
    assert_eq!(r2.area(), 30);

    println!("reexport 样例运行通过");
}