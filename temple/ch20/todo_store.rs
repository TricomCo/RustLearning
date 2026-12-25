//! 样例：存储层 —— JSON 文件持久化（第 20.4 节）
//! 运行：cargo run -p ch20 --bin todo_store
//! 说明：load 支持文件不存在→空表；save 写出 pretty JSON；路径参数化避免污染真实文件（陷阱5）。

use anyhow::Result;
use ch20::model::TodoList;
use ch20::store;
use std::path::PathBuf;

fn main() -> Result<()> {
    // 用临时路径，避免污染样例仓库
    let path: PathBuf = std::env::temp_dir().join("temple_ch20_todo.json");
    let _ = std::fs::remove_file(&path);

    // 1) 文件不存在 → 空列表
    let list = store::load(&path)?;
    assert!(list.todos.is_empty());

    // 2) 加数据并保存
    let mut list = TodoList::default();
    let id = list.add(String::from("测试持久化"));
    assert!(list.mark_done(id).is_some());
    store::save(&path, &list)?;

    // 3) 重新从磁盘加载，验证持久化
    let loaded = store::load(&path)?;
    assert_eq!(loaded.todos.len(), 1);
    assert!(loaded.todos[0].done);
    assert_eq!(loaded.todos[0].title, "测试持久化");

    // 4) 文件内容是 pretty JSON（含换行缩进）
    let raw = std::fs::read_to_string(&path)?;
    assert!(raw.contains("\"next_id\""));
    assert!(raw.contains('\n'));

    // 5) 非法 JSON → 友好错误而非崩溃
    std::fs::write(&path, "{ 这不是合法JSON !")?;
    let r = store::load(&path);
    assert!(r.is_err());
    let msg = format!("{:?}", r.err());
    assert!(msg.contains("解析 JSON 失败"), "{msg}");

    // 清理
    let _ = std::fs::remove_file(&path);
    println!("todo_store 样例运行通过");
    Ok(())
}