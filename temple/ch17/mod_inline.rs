//! 样例：内联模块 —— 模块划分与 pub 可见性（第 17.2.1 节）
//! 运行：cargo run -p ch17 --bin mod_inline
//! 模块可写在同一个文件内（内联模块）。

mod math {
    // 公有函数：模块外部可见
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    pub fn mul(a: i32, b: i32) -> i32 {
        a * b
    }
    // 私有函数：仅本模块可调用
    fn secret() -> i32 {
        42
    }
    // 模块内可访问自己的私有项
    pub fn secret_value() -> i32 {
        secret()
    }
}

fn main() {
    assert_eq!(math::add(2, 3), 5);
    assert_eq!(math::mul(2, 3), 6);
    assert_eq!(math::secret_value(), 42);
    // math::secret() 编译报错（私有），见文档 17.2.1

    // 嵌套模块
    mod outer {
        pub mod inner {
            pub fn ping() -> &'static str {
                "pong"
            }
        }
    }
    assert_eq!(outer::inner::ping(), "pong");

    println!("mod_inline 样例运行通过");
}