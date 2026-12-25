//! 样例：树的父指针 —— 父强子强，子指父用 Weak（第 21.3 节）
//! 运行：cargo run -p ch21 --bin tree_parent
//! 说明：leaf.parent 是 Weak<Node>，drop(branch) 后 leaf 访问父得到 None（而非悬垂指针）。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    #[allow(dead_code)]
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    // 子指父（弱引用，不阻止父释放）
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    // 计数验证：
    // leaf 强引用 = 自身 + branch.children 的 clone = 2；leaf 无弱引用（leaf.parent 指向的是 branch）
    assert_eq!(Rc::strong_count(&leaf), 2);
    assert_eq!(Rc::weak_count(&leaf), 0);

    // branch 强引用 = 仅自身 = 1；branch 弱引用 = leaf.parent 持有的 Weak = 1
    assert_eq!(Rc::strong_count(&branch), 1);
    assert_eq!(Rc::weak_count(&branch), 1);

    // 通过弱引用访问父
    let parent_value = leaf.parent.borrow().upgrade().map(|p| p.value);
    assert_eq!(parent_value, Some(5));

    // 释放 branch 后，leaf 的弱引用无法让 branch 复活
    drop(branch);
    assert!(leaf.parent.borrow().upgrade().is_none());
    println!("drop(branch) 后 leaf 访问父 → None（不会悬垂）");

    println!("tree_parent 样例运行通过");
}