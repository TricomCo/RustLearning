//! 样例：Display vs Debug —— 两种打印格式化（第 13.2 节）
//! 运行：cargo run -p ch13 --bin display_debug
//! Debug 自动 derive；Display 必须手动实现。

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Person {
    name: String,
    age: u8,
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}（{}岁）", self.name, self.age)
    }
}

fn main() {
    let p = Person { name: String::from("张三"), age: 30 };

    // Debug：结构化调试信息
    let dbg = format!("{p:?}");
    assert!(dbg.starts_with("Person { name: \"张三\""));
    // Debug 美化：多行
    let pretty = format!("{p:#?}");
    assert!(pretty.contains("age: 30"));

    // Display：面向用户的友好输出
    let disp = format!("{p}");
    assert_eq!(disp, "张三（30岁）");

    // 两者可同时存在，互不冲突
    println!("{p}"); // 张三（30岁）
    println!("{p:?}");
    println!("{p:#?}"); // 多行版

    println!("display_debug 样例运行通过");
}