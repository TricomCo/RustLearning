//! 样例：Mutex<T> 基础 —— 互斥与走开的 guard 自动释放（第 24.1.1 节）
//! 运行：cargo run -p ch24 --bin mutex_basic
//! 说明：lock() 返回 MutexGuard；guard 在作用域结束 drop 自动解锁，杜绝"忘解锁"。

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(vec![1, 2, 3]));

    let data2 = Arc::clone(&data);
    let h = thread::spawn(move || {
        let mut v = data2.lock().unwrap(); // 阻塞直到拿到锁
        v.push(4); // 通过 guard 的 DerefMut 修改
    }); // 块结束 guard 自动释放（unlock）

    h.join().unwrap();
    // 主线程再读（sleep 在此处非必要，join 已保证写完）
    let v = data.lock().unwrap();
    assert_eq!(*v, vec![1, 2, 3, 4]);
    println!("mutex_basic 样例运行通过（vec 当前长度 {}）", v.len());
}