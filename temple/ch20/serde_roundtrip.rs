//! 样例：serde 序列化/反序列化基础（第 20.3 节）
//! 运行：cargo run -p ch20 --bin serde_roundtrip
//! 说明：derive(Serialize, Deserialize) 一行派生态；to_string_pretty 输出结构；rename_all 改字段风格。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}

/// 字段重命名演示：蛇形 → camelCase
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct CamelTodo {
    id: u32,
    created_at: String,
}

fn main() {
    // 1) 序列化：T -> JSON 字符串
    let t = Todo {
        id: 1,
        title: String::from("买牛奶"),
        done: false,
    };
    let json = serde_json::to_string(&t).unwrap();
    assert_eq!(json, r#"{"id":1,"title":"买牛奶","done":false}"#);

    // 2) 反序列化：JSON 字符串 -> T
    let back: Todo = serde_json::from_str(&json).unwrap();
    assert_eq!(back, t);

    // 3) to_string_pretty：多行缩进，用于写文件
    let pretty = serde_json::to_string_pretty(&t).unwrap();
    assert!(pretty.contains("\n  \"id\": 1"));

    // 4) 缺字段 => 反序列化错误（非崩溃）
    let r = serde_json::from_str::<Todo>(r#"{"id":1}"#);
    assert!(r.is_err());

    // 5) rename_all = "camelCase"：字段名风格转换
    let ct = CamelTodo {
        id: 9,
        created_at: String::from("2025-01-01"),
    };
    let j = serde_json::to_string(&ct).unwrap();
    assert!(j.contains("\"createdAt\""));
    assert!(!j.contains("created_at"));

    println!("serde_roundtrip 样例运行通过");
}