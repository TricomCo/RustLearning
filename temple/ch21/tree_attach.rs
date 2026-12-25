//! 样例：实战 —— 用 Weak 建可安全释放的二叉树（第 21 章实战任务）
//! 运行：cargo run -p ch21 --bin tree_attach
//! 说明：attach() 建立父子双向链接；child.parent 用 Option<Weak>；
//!       删除子树后 upgrade() 得 None；观察 strong/weak 计数变化。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Option<Weak<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            parent: RefCell::new(None),
            children: RefCell::new(vec![]),
        })
    }
}

/// 把 child 加入 parent.children，并把 parent 的 Weak 设给 child.parent
fn attach(parent: &Rc<Node>, child: &Rc<Node>) {
    *child.parent.borrow_mut() = Some(Rc::downgrade(parent));
    parent.children.borrow_mut().push(Rc::clone(child));
}

fn main() {
    let root = Node::new(1);
    let child = Node::new(2);
    let grand = Node::new(3);

    attach(&root, &child);
    attach(&child, &grand);

    // grand 强计数: grand自身 + child.children 的clone = 2
    assert_eq!(Rc::strong_count(&grand), 2);
    // grand 弱计数: grand 无弱引用 → 0
    assert_eq!(Rc::weak_count(&grand), 0);

    // child 弱计数: root→child 没有 weak，child.parent 指向 root；grand.parent 指向 child
    // grand.parent 是 Weak → child 的弱计数 +1
    assert_eq!(Rc::weak_count(&child), 1);

    // 通过 upgrade 访问父
    let parent_val = grand.parent.borrow().as_ref().unwrap().upgrade().unwrap().value;
    assert_eq!(parent_val, 2);

    // 删除子树：先把 child 从 root.children 移除，再 drop(child)
    // 这样 child 的唯一强引用消失，child 及其 children（含 grand）才会真正释放
    root.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, &child));
    drop(child);

    // grand 强计数: 只剩 grand 自身（child 释放后，child.children 不再持有 grand）→ 1
    assert_eq!(Rc::strong_count(&grand), 1);
    assert!(grand.parent.borrow().as_ref().unwrap().upgrade().is_none());

    // root 强计数不受影响：root 自身 + 无其他引用 → 1
    assert_eq!(Rc::strong_count(&root), 1);

    println!("tree_attach 样例运行通过（删除子树后 upgrade() → None）");
}