// ⚠️ 依赖上文工程结构：todo_cli 是本章要建的 crate（src/model.rs），此块放在它的 tests/ 里
# 第 20 章 · 综合实战：命令行待办应用 + JSON 持久化

> **本章目标**：把 1~19 章串联成一个生产级小工具——待办清单（todo CLI），并引入大神级序列化库 serde（JSON 持久化）。
> 学完你将能：独立完成一个"增删改查 + 文件持久化 + 命令交互"的完整 CLI 应用，理解 serde 的派生态与工程组织。

---

## 20.1 需求梳理（像真实项目一样先定规格）

**功能清单：**
1. `add "买牛奶"` — 新增待办
2. `list` — 列出所有待办（带状态 ✅/⬜）
3. `done <id>` — 标记完成
4. `remove <id>` — 删除
5. 数据持久化到 `todo.json`
6. `--help` 友好提示

**技术选型：**
- serde + serde_json：JSON 序列化/反序列化
- clap：命令行解析
- anyhow：错误处理

---

## 20.2 Cargo.toml 依赖

```toml
[package]
name = "todo_cli"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
clap = { version = "4", features = ["derive"] }
anyhow = "1"
```

```bash
cargo new todo_cli && cd todo_cli
cargo add serde --features derive
cargo add serde_json
cargo add clap --features derive
cargo add anyhow
```

---

## 20.3 模型层：用 serde 定义待办结构

```rust
// src/model.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TodoList {
    pub todos: Vec<Todo>,
    pub next_id: u32,
}

impl TodoList {
    pub fn add(&mut self, title: String) -> u32 {
        let id = self.next_id;
        self.todos.push(Todo { id, title, done: false });
        self.next_id += 1;
        id
    }

    pub fn mark_done(&mut self, id: u32) -> Option<()> {
        let t = self.todos.iter_mut().find(|t| t.id == id)?;
        t.done = true;
        Some(())
    }

    pub fn remove(&mut self, id: u32) -> Option<Todo> {
        let idx = self.todos.iter().position(|t| t.id == id)?;
        Some(self.todos.remove(idx))
    }
}
```

> 知识点：`#[derive(Serialize, Deserialize)]` 两行注解让结构体直接可 JSON 化。这就是 serde 的"声明式序列化"。

---

## 20.4 存储层：文件读写 + JSON

```rust
// ⚠️ 依赖 todo_cli 多文件工程结构，不能作为单文件编译。
// src/store.rs
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::model::TodoList;

const FILE: &str = "todo.json";

pub fn load() -> Result<TodoList> {
    if !Path::new(FILE).exists() {
        return Ok(TodoList::default());
    }
    let raw = fs::read_to_string(FILE)
        .with_context(|| "读取文件失败")?;
    let list = serde_json::from_str(&raw)
        .with_context(|| "解析 JSON 失败")?;
    Ok(list)
}

pub fn save(list: &TodoList) -> Result<()> {
    let raw = serde_json::to_string_pretty(list)
        .context("序列化失败")?;
    fs::write(FILE, raw).context("写入文件失败")?;
    Ok(())
}
```

> `with_context`/`context`（anyhow）给错误补充"人话"上下文——调试友好。

---

## 20.5 入口：clap 命令解析

```rust
// ⚠️ 依赖 todo_cli 多文件工程结构，不能作为单文件编译。
// src/main.rs
mod model;
mod store;

use clap::{Parser, Subcommand};
use anyhow::Result;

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

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut todos = store::load()?;

    match cli.command {
        Commands::Add { title } => {
            let id = todos.add(title);
            println!("已添加 #{}", id);
        }
        Commands::List => {
            if todos.todos.is_empty() {
                println!("暂无待办 🎉");
            } else {
                for t in &todos.todos {
                    let mark = if t.done { "✅" } else { "⬜" };
                    println!("{mark} #{} {}", t.id, t.title);
                }
            }
        }
        Commands::Done { id } => {
            match todos.mark_done(id) {
                Some(()) => println!("已完成 #{}", id),
                None => eprintln!("找不到 #{id}"),
            }
        }
        Commands::Remove { id } => {
            match todos.remove(id) {
                Some(t) => println!("已删除 #{} {}", t.id, t.title),
                None => eprintln!("找不到 #{id}"),
            }
        }
    }
    store::save(&todos)?;
    Ok(())
}
```

---

## 20.6 单元测试

```rust
// ⚠️ 依赖 todo_cli 多文件工程结构，不能作为单文件编译。
// tests/cli_test.rs
use todo_cli::model::TodoList;
```

（需要把 model 从 lib 暴露，见下节重构）

---

## 20.7 重构：拆出 lib，让逻辑可测试

```rust
// ⚠️ 依赖 todo_cli 多文件工程结构，不能作为单文件编译。
// src/lib.rs
pub mod model;
pub mod store;

// src/main.rs 改为
use todo_cli::{model, store};
```

测试（tests/store_test.rs）：

```rust
// ⚠️ 依赖 todo_cli 多文件工程结构，不能作为单文件编译。
use todo_cli::model;
use todo_cli::store;

#[test]
fn add_and_done() {
    let mut list = model::TodoList::default();
    let id = list.add(String::from("测试任务"));
    list.mark_done(id);
    assert!(list.todos[0].done);
}
```

（注意：store::save/load 会真实写 todo.json，测试可改用临时路径参数化，简单做法：测试 store 时用内存 list 直接跑模型逻辑。）

---

## 🎯 本章验收标准

1. `cargo run -- add "学 Rust"` 然后重跑 `list` 数据还在——持久化验证。
2. 直接看文件内容验证结构：Windows 用 `type todo.json`，Linux/macOS 用 `cat todo.json`。
3. `done <id>`、`remove <id>` 工作正常。
4. 手写 `todo.json` 一个非法 JSON。`cargo run -- list` 应报友好错误而非崩溃。

**扩展任务（强烈推荐做）**
1. 表格输出（用 `{:>4}` 对齐）。
2. 增加 `list --all` / `list --pending` 过滤。
3. 排序：done 靠后。
4. 统计：`stats` 显示总数/已完成数。
5. 支持多选 `done 1 2 3`。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘了 derive Serialize/Deserialize | `the trait bound Todo: Serialize is not satisfied` | `cargo add serde --features derive` + `#[derive(Serialize, Deserialize)]` |
| JSON 字段名风格不合前端口味 | 与业务约定不符 | 在结构体上标 `#[serde(rename_all = "camelCase")]` |
| 文件不存在直接读 | error opening | 先 `Path::exists()` 判断 |
| 命令参数不匹配 | clap 解析失败 | 用枚举 + Subcommand 做结构天然校验 |
| store 测试污染真实文件 | 测试互相干扰 | 传入路径参数 `save(list, path)` |

---

## 本章小结

- 完整小程序分层：模型（serde）→ 存储（JSON 文件）→ 命令（clap）→ 入口（match）。
- serde ≠ 序列化"魔法"，而是安全、零拷贝、可配置的 Rust 首选方案。
- anyhow 给错误加上下文；测试走 lib 层不污染 main。
- 这是"会写小工具"的最后一个台阶，之后进入 Rust 的另一面：并发与 Web。

**进阶阅读**
- serde 官方书《Serde Book》
- clap v4 示例集

---

## 📁 本章可运行样例索引（temple/ch20）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch20 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `serde_roundtrip.rs` | serde 序列化/反序列化基础（第 20.3 节） | `cargo run -p ch20 --bin serde_roundtrip` |
| `todo_model.rs` | 模型层 —— TodoList 增删改查（第 20.3 节） | `cargo run -p ch20 --bin todo_model` |
| `todo_store.rs` | 存储层 —— JSON 文件持久化（第 20.4 节） | `cargo run -p ch20 --bin todo_store` |
| `todo_cli.rs` | 完整 CLI —— clap 命令解析 + 待办增删改查 + 持久化（第 20.5 节） | `cargo run -p ch20 --bin todo_cli` |
| `todo_ext.rs` | 扩展功能 —— 对齐输出 / 过滤 / 排序 / 统计（第 20 章扩展任务 1~4） | `cargo run -p ch20 --bin todo_ext` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`demo()`, `pending()`, `print_aligned()`, `stats()`
- 结构体：`CamelTodo`
- 枚举：—
- trait：—


## ✅ 本章自测

1. serde 的 derive 实际上做了什么？（→20.3）
2. 为什么把逻辑放 lib 比全塞 main 更好测？（→20.7）
3. `to_string_pretty` 与 `to_string` 输出差异？（→20.4）
4. 遇到"字段名风格"问题你第一反应查什么？（→陷阱2）