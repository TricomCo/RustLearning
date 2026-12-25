//! 样例：Arc<Mutex<T>> 共享可变计数 + Send/Sync（第 22.3~22.4 节）
//! 运行：cargo run -p ch22 --bin arc_mutex_share
//! 说明：Rc 不能跨线程（非 Send）；Arc 原子引用计数可跨线程，再加 Mutex 保护可变数据。

use std::sync::{Arc, Mutex};
use std::thread;

/// 编译期演示型约束：只有 Send + Sync 的类型才能传给本函数
fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    // Rc 不能跨线程：下面这行是反例，若取消注释会编译失败
    // let rc = std::rc::Rc::new(1);
    // thread::spawn(move || { let _ = *rc; });
    //        ^^^^^^^^^^^^^^^ `Rc<i32>` cannot be sent between threads safely

    // Arc 是 Send + Sync
    assert_send_sync::<Arc<String>>();

    // 共享计数器：Arc 提供多线程访问，Mutex 保障写互斥
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let c = Arc::clone(&counter);
        let h = thread::spawn(move || {
            let mut g = c.lock().expect("锁中毒");
            *g += 1;
        });
        handles.push(h);
    }
    for h in handles {
        h.join().expect("子线程 panic");
    }

    let total = *counter.lock().expect("锁中毒");
    assert_eq!(total, 10);
    println!("arc_mutex_share 样例运行通过（10 线程共享自增 → {total}）");
}