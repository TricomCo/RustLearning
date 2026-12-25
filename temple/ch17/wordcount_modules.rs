//! 样例：实战 —— 第16章词频工具重构成三模块工程（第 17.5 节）
//! 运行：cargo run -p ch17 --bin wordcount_modules
//! 说明：单 bin 文件内用子模块模拟 lib.rs/wc.rs 的分工；
//!       真实工程请按文档建立 src/main.rs + lib.rs + wc.rs。

#[path = "helper/wc_split.rs"]
mod wc;

#[path = "helper/errors_split.rs"]
mod errors;

use wc::count_words;

fn main() {
    let text = "a a b a c b";
    let freq = count_words(text);
    assert_eq!(freq.get("a"), Some(&3));
    assert_eq!(freq.get("b"), Some(&2));
    assert_eq!(freq.get("c"), Some(&1));
    assert_eq!(freq.get("z"), None);

    // 错误模块：文件不存在演示类型化错误
    if errors::read_or_none("该文件肯定不存在.txt").is_some() {
        panic!("不应有内容");
    }

    println!("wordcount_modules 样例运行通过");
}