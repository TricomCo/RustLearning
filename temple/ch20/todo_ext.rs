//! 样例：扩展功能 —— 对齐输出 / 过滤 / 排序 / 统计（第 20 章扩展任务 1~4）
//! 运行：cargo run -p ch20 --bin todo_ext

use ch20::model::TodoList;

/// `{:>4}` 对齐输出演示
fn print_aligned(list: &TodoList) {
    for t in &list.todos {
        let mark = if t.done { "[x]" } else { "[ ]" };
        // 宽度 >=4 右对齐；中文标题对不准是终端 CJK 宽度问题，只演示语法
        println!("{mark} {:>4} {}", t.id, t.title);
    }
}

fn main() {
    let mut list = TodoList::default();
    let a = list.add(String::from("三分之一理性"));
    let b = list.add(String::from("读《乡村生活》"));
    let _c = list.add(String::from("洗衣服"));
    list.mark_done(b);

    // 1) 对齐输出（不 panic 即可）
    print_aligned(&list);

    // 2) pending 过滤
    let pending: Vec<_> = list.pending().map(|t| t.title.clone()).collect();
    assert_eq!(pending, ["三分之一理性", "洗衣服"]);

    // 3) 排序：done 靠后（稳定排序，维持同组相对顺序）
    let mut sorted = list.todos.clone();
    sorted.sort_by_key(|t| t.done);
    assert!(!sorted[0].done);
    assert!(sorted.last().unwrap().done);

    // 4) stats 统计
    let (total, done) = list.stats();
    assert_eq!((total, done), (3, 1));

    println!("todo_ext 样例运行通过（{} 项，{done} 已完成）", a + 2);
}