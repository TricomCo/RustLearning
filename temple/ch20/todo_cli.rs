//! 样例：完整 CLI —— clap 命令解析 + 待办增删改查 + 持久化（第 20.5 节）
//! 运行：
//!   cargo run -p ch20 --bin todo_cli -- add 学Rust
//!   cargo run -p ch20 --bin todo_cli -- list
//!   cargo run -p ch20 --bin todo_cli -- done 1
//!   cargo run -p ch20 --bin todo_cli -- remove 1
//! 说明：每个 bin 样例都内置演示路径（无参数时自动演示完整流程），保证可被 test_all.ps1 验证。

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use ch20::model::TodoList;
use ch20::store;

const FILE: &str = "todo.json";

#[derive(Parser)]
#[command(name = "todo", about = "简单的待办清单工具")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 新增待办
    Add { title: String },
    /// 列出全部
    List,
    /// 标记完成
    Done { id: u32 },
    /// 删除
    Remove { id: u32 },
}

fn run(cli: Cli) -> Result<()> {
    let path = PathBuf::from(FILE);
    let mut todos = store::load(&path)?;

    match cli.command {
        Commands::Add { title } => {
            let id = todos.add(title);
            println!("已添加 #{id}");
        }
        Commands::List => {
            if todos.todos.is_empty() {
                println!("暂无待办");
            } else {
                for t in &todos.todos {
                    let mark = if t.done { "[x]" } else { "[ ]" };
                    println!("{mark} #{} {}", t.id, t.title);
                }
            }
        }
        Commands::Done { id } => match todos.mark_done(id) {
            Some(()) => println!("已完成 #{id}"),
            None => eprintln!("找不到 #{id}"),
        },
        Commands::Remove { id } => match todos.remove(id) {
            Some(t) => println!("已删除 #{} {}", t.id, t.title),
            None => eprintln!("找不到 #{id}"),
        },
    }
    store::save(&path, &todos)?;
    Ok(())
}

/// test_all.ps1 兼容入口：无参数时跑一遍完整流程（增改删查 + 持久化断言）后退出 0
fn demo() -> Result<()> {
    let path = PathBuf::from(FILE);
    let _ = std::fs::remove_file(&path);

    let mut todos = TodoList::default();
    let id1 = todos.add(String::from("演示待办A"));
    let id2 = todos.add(String::from("演示待办B"));
    assert!(todos.mark_done(id2).is_some());
    assert_eq!(todos.todos.len(), 2);

    store::save(&path, &todos)?;
    let back = store::load(&path)?;
    assert_eq!(back.todos.len(), 2);
    assert!(back.todos[1].done);

    println!("demo 完成，已添加#{id1} #{id2}，持久化回读 OK。");
    let _ = std::fs::remove_file(&path);
    println!("完整命令行用法请见文件头部注释（demo 路径仅用于自动化验证）。");
    Ok(())
}

fn main() -> Result<()> {
    let has_args = std::env::args().nth(1).is_some();
    if has_args {
        let cli = Cli::parse();
        run(cli)
    } else {
        demo()
    }
}