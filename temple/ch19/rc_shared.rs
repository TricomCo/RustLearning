//! 样例：Rc<T> —— 引用计数共享所有权（第 19.3 节）
//! 运行：cargo run -p ch19 --bin rc_shared
//! 说明：Rc::clone 只是计数 +1（O(1)），不复制数据；Rc 不可跨线程。

use std::rc::Rc;

#[derive(Debug)]
struct TreeNode {
    value: i32,
    children: Vec<Rc<TreeNode>>,
}

fn main() {
    // 1) 多 owner 共享同一个 String
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    assert_eq!(Rc::strong_count(&a), 3);
    assert_eq!(*a, *b);
    assert_eq!(*b, "shared");
    assert_eq!(c.as_str(), "shared");

    // 释放 c，计数回到 2
    drop(c);
    assert_eq!(Rc::strong_count(&a), 2);

    // 2) Rc 修复树的"多子节点共享同一叶子"
    let leaf = Rc::new(TreeNode { value: 3, children: vec![] });
    let root = TreeNode {
        value: 1,
        children: vec![Rc::clone(&leaf), Rc::clone(&leaf)],
    };
    assert_eq!(root.children.len(), 2);
    // 两个子节点指向同一个 leaf
    assert!(Rc::ptr_eq(&root.children[0], &root.children[1]));
    assert_eq!(root.children[0].value, 3);

    // 3) 文档中的共享修改：通过 Rc 的不可变引用读共享值
    let r = Rc::new(10);
    let s = Rc::clone(&r);
    assert_eq!(*r + *s, 20);

    println!("rc_shared 样例运行通过");
}