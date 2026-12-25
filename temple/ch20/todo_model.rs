//! 样例：模型层 —— TodoList 增删改查（第 20.3 节）
//! 运行：cargo run -p ch20 --bin todo_model
//! 说明：逻辑放 lib，bin 只负责演示与断言 —— 可测试性的起点。

use ch20::model::TodoList;

fn main() {
    let mut list = TodoList::default();
    assert!(list.todos.is_empty());

    // add：返回自增 id
    let id1 = list.add(String::from("买牛奶"));
    let id2 = list.add(String::from("写 Rust 作业"));
    assert_eq!(id1, 0);
    assert_eq!(id2, 1);
    assert_eq!(list.todos.len(), 2);
    assert!(!list.todos[0].done);
    assert_eq!(list.next_id, 2);

    // mark_done
    assert!(list.mark_done(id1).is_some());
    assert!(list.todos[0].done);
    // 不存在 id 返回 None
    assert!(list.mark_done(99).is_none());

    // remove：返回被删除项
    let removed = list.remove(id2).unwrap();
    assert_eq!(removed.title, "写 Rust 作业");
    assert_eq!(list.todos.len(), 1);
    assert!(list.remove(123).is_none());

    // 扩展：pending / stats
    let mut l2 = TodoList::default();
    l2.add(String::from("a"));
    l2.mark_done(l2.todos[0].id);
    l2.add(String::from("b"));
    assert_eq!(l2.pending().count(), 1);
    assert_eq!(l2.stats(), (2, 1));

    println!("todo_model 样例运行通过");
}