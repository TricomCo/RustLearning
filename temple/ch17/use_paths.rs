//! 样例：use 路径 —— 各种导入写法（第 17.3 节）
//! 运行：cargo run -p ch17 --bin use_paths
//! 演示文件模块：mod math_split（来自 helper/math_split.rs）。

#[path = "helper/math_split.rs"]
mod math_split;

use std::collections::HashMap;
// 命名空间导入（io 模块整体，避免内部类型逐个列出）
use std::io;
// 多符号导入 + as 改名
use math_split::{add, sub as subtract};

// crate 顶层常量，供嵌套模块通过 super:: 访问
const TOP_VALUE: i32 = 99;

fn main() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(subtract(5, 3), 2);
    assert_eq!(math_split::add(10, 20), 30); // 路径亦可完整引用

    let mut map: HashMap<&str, i32> = HashMap::new();
    map.insert("k", 1);
    assert_eq!(map.get("k"), Some(&1));

    // self / super 相对路径
    mod nest {
        pub const V: i32 = 100;
        pub fn get() -> i32 {
            super::TOP_VALUE
        }
    }
    const TOP_VALUE_INNER: i32 = 99;
    assert_eq!(nest::V, 100);
    assert_eq!(nest::get(), 99);
    assert_eq!(TOP_VALUE_INNER, 99);

    // io 命名空间导入示例（防止未使用）
    let _ = io::stdin();
    let _ = u32::from('a'); // char → u32 是标准实现的 From
    let _ = std::env!("CARGO_PKG_NAME").to_string();

    println!("use_paths 样例运行通过");
}