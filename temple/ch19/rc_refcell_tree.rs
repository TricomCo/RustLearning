//! 样例：实战 —— Rc<RefCell<T>> 二叉树共享可变节点（第 19.6 节）
//! 运行：cargo run -p ch19 --bin rc_refcell_tree
//! 说明：Rc 共享所有权 + RefCell 内部可变，多个 Rc 引用同一个可变节点。

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Rc<RefCell<Node>>>,
    right: Option<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(value: i32) -> Node {
        Node {
            value,
            left: None,
            right: None,
        }
    }
}

fn main() {
    // 叶子：被多个父节点共享
    let leaf = Rc::new(RefCell::new(Node::new(3)));
    let root = Rc::new(RefCell::new(Node {
        value: 1,
        left: Some(Rc::clone(&leaf)),
        right: None,
    }));

    // 共享内可变：通过其中一个 Rc 修改叶子
    leaf.borrow_mut().value = 42;
    assert_eq!(root.borrow().left.as_ref().unwrap().borrow().value, 42);

    // 通过另外的引用也能看到新值（同一块内存）
    let leaf2 = Rc::clone(&leaf);
    assert_eq!(leaf2.borrow().value, 42);

    // 计数验证：leaf本身 + root的clone + leaf2的clone = 3 个强引用
    assert!(Rc::ptr_eq(&leaf, &leaf2));
    assert_eq!(Rc::strong_count(&leaf), 3);

    // 在树上再挂一个右子树
    let right = Rc::new(RefCell::new(Node::new(7)));
    {
        let mut root_ref = root.borrow_mut();
        root_ref.right = Some(Rc::clone(&right));
    }
    // 通过 root 访问右子树并修改
    root.borrow()
        .right
        .as_ref()
        .unwrap()
        .borrow_mut()
        .value += 1;
    assert_eq!(right.borrow().value, 8);

    println!("rc_refcell_tree 样例运行通过");
}