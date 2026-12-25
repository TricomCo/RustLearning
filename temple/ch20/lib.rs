//! ch20 综合实战：待办应用核心库
//! 模型层 + 存储层，供各 bin 样例复用，也演示「逻辑放 lib 才可测试」的工程组织（第 20.7 节）。

pub mod model {
    use serde::{Deserialize, Serialize};

    /// 单条待办
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    pub struct Todo {
        pub id: u32,
        pub title: String,
        pub done: bool,
    }

    /// 待办集合（带自增 id）
    #[derive(Debug, Default, Serialize, Deserialize)]
    pub struct TodoList {
        pub todos: Vec<Todo>,
        pub next_id: u32,
    }

    impl TodoList {
        pub fn add(&mut self, title: String) -> u32 {
            let id = self.next_id;
            self.todos.push(Todo {
                id,
                title,
                done: false,
            });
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

        /// 未完成列表（扩展：list --pending）
        pub fn pending(&self) -> impl Iterator<Item = &Todo> {
            self.todos.iter().filter(|t| !t.done)
        }

        /// 统计（总数, 已完成数）：扩展 stats
        pub fn stats(&self) -> (usize, usize) {
            let done = self.todos.iter().filter(|t| t.done).count();
            (self.todos.len(), done)
        }
    }
}

pub mod store {
    use super::model::TodoList;
    use anyhow::{Context, Result};
    use std::fs;
    use std::path::Path;

    /// 从 JSON 文件加载；文件不存在返回空列表
    pub fn load(path: &Path) -> Result<TodoList> {
        if !path.exists() {
            return Ok(TodoList::default());
        }
        let raw = fs::read_to_string(path).with_context(|| "读取文件失败")?;
        let list = serde_json::from_str(&raw).with_context(|| "解析 JSON 失败")?;
        Ok(list)
    }

    /// 保存为 pretty JSON
    pub fn save(path: &Path, list: &TodoList) -> Result<()> {
        let raw = serde_json::to_string_pretty(list).context("序列化失败")?;
        fs::write(path, raw).context("写入文件失败")?;
        Ok(())
    }
}