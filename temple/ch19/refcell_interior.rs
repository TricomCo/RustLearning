//! 样例：RefCell<T> —— 内部可变性（第 19.4 节）
//! 运行：cargo run -p ch19 --bin refcell_interior
//! 说明：&self 方法内通过 RefCell 改内部数据；借用规则推迟到运行时检查。

use std::cell::RefCell;

struct Messenger {
    sent: RefCell<Vec<String>>,
}

impl Messenger {
    fn new() -> Self {
        Messenger {
            sent: RefCell::new(vec![]),
        }
    }
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(msg.to_string());
    }
    fn sent_messages(&self) -> usize {
        self.sent.borrow().len()
    }
}

fn main() {
    let m = Messenger::new();
    m.send("hi");
    m.send("world");
    assert_eq!(m.sent_messages(), 2);

    // borrow() / borrow_mut() 用法
    assert_eq!(m.sent.borrow()[1], "world");
    {
        let mut inner = m.sent.borrow_mut();
        inner.push("again".to_string());
    }
    assert_eq!(m.sent_messages(), 3);

    // 反例：borrow 存活期间 borrow_mut 会运行时 panic
    let r = m.sent.borrow();
    let did_panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = m.sent.borrow_mut();
    }));
    assert!(did_panic.is_err());
    drop(r);

    println!("refcell_interior 样例运行通过");
}