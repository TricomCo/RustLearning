//! 样例：RwLock<T> 读写分离 —— 读多写少的配置缓存（第 24.3 节 + 实战任务 4）
//! 运行：cargo run -p ch24 --bin rwlock_cache
//! 说明：read() 拿 RwLockReadGuard 可并行；write() 独占 WriteGuard。
//!       读多写少场景允许多读者并发，比 Mutex 更高效。

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let cache: Arc<RwLock<HashMap<String, i32>>> =
        Arc::new(RwLock::new(HashMap::from([("a".to_string(), 1)])));

    // 多个读者并发读
    let mut readers = vec![];
    for i in 0..4 {
        let c = Arc::clone(&cache);
        readers.push(thread::spawn(move || {
            let map = c.read().unwrap();
            let v = map.get("a").copied().unwrap_or(-1);
            (i, v)
        }));
    }
    for r in readers {
        let (i, v) = r.join().unwrap();
        assert_eq!(v, 1, "reader {i} 读到一致数据");
    }

    // 写者独占更新
    let c = Arc::clone(&cache);
    let writer = thread::spawn(move || {
        let mut map = c.write().unwrap();
        map.insert("a".to_string(), 999);
    });
    writer.join().unwrap();

    let map = cache.read().unwrap();
    assert_eq!(map.get("a"), Some(&999));
    let keys: Vec<_> = map.keys().map(|s| s.as_str()).collect();
    assert!(keys.contains(&"a"));
    println!("rwlock_cache 样例运行通过（4 读者并行 + 1 写者更新到 999）");
}