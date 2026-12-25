//! 样例：锁中毒（Poisoning）与恢复（第 24.1.2 节）
//! 运行：cargo run -p ch24 --bin poisoning
//! 说明：持锁线程 panic → 锁进入中毒状态，后续 lock() 返回 Err；
//!       可用 poison.into_inner() 选择性信任内部数据。

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m: Arc<Mutex<i32>> = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);

    let h = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g = 42;
        panic!("持锁 panic，锁被污染");
    });
    let _ = h.join(); // 忽略 Err(panic)

    // 主线程重新取锁：返回 Err(中毒)
    let poisoned = match m.lock() {
        Ok(_) => false,
        Err(poison) => {
            // 选择信任内部数据：into_inner 恢复出 MutexGuard，读到 42
            let g = poison.into_inner();
            println!("锁被污染, 内部值: {}", *g);
            assert_eq!(*g, 42);
            true
        }
    };
    assert!(poisoned, "持锁 panic 后自身应返回 Err");
    println!("poisoning 样例运行通过（锁中毒已被检测并恢复）");
}