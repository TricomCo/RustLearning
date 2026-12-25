//! 样例：Box<T> —— 堆上分配 + 递归类型（第 19.2 节）
//! 运行：cargo run -p ch19 --bin box_basics

use List::*;

/// 递归枚举：Cons 持有 Box<List> 打破无限递归
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    // 1) 数据放堆上，Deref 透明解引用
    let b = Box::new(5);
    assert_eq!(*b, 5);
    let sum = *b + 1;
    assert_eq!(sum, 6);

    // 2) 递归类型：链表 1 -> 2 -> 3
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));

    // 遍历统计节点数
    let mut count = 0;
    let mut cur: &List = &list;
    while let Cons(_, tail) = cur {
        count += 1;
        cur = tail;
    }
    assert_eq!(count, 3);

    // 3) 读取链表头值验证结构
    if let Cons(v, _) = &list {
        assert_eq!(*v, 1);
    } else {
        unreachable!();
    }

    println!("box_basics 样例运行通过（{list:?}）");
}