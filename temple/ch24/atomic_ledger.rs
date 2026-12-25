//! 样例：实战 —— 账本系统（Atomic 计数器 + Mutex<Vec<Transaction>>）与 CAS（第 24.4~24.5 节）
//! 运行：cargo run -p ch24 --bin atomic_ledger
//! 说明：无锁计数器用 fetch_add；上榜用 compare_exchange 实现"只跑一次"；
//!       账本用 Mutex 保护 Vec 让多线程追加不冲突。

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

// —— 24.4 CAS：只初始化一次 ——
static INIT: AtomicBool = AtomicBool::new(false);
fn init_once() -> bool {
    INIT.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok()
}

// —— 实战任务 1：账本系统（并发版）——
struct Transaction {
    id: usize,
    amount: i32,
}

fn main() {
    // 无锁计数器（24.4）
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];
    for _ in 0..8 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            c.fetch_add(1, Ordering::Relaxed);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(counter.load(Ordering::Relaxed), 8);
    println!("原子计数器: {}", counter.load(Ordering::Relaxed));

    // CAS：并发下只有一次真正初始化
    let mut hits = vec![];
    for i in 0..6 {
        let already = init_once();
        hits.push((i, already));
    }
    assert_eq!(hits.iter().filter(|(_, done)| *done).count(), 1);
    println!("CAS 只初始化一次: hits = {hits:?}");

    // 账本系统：10 线程各加 100 笔
    let ledger: Arc<Mutex<Vec<Transaction>>> = Arc::new(Mutex::new(Vec::new()));
    let mut writers = vec![];
    for w in 0..10 {
        let l = Arc::clone(&ledger);
        writers.push(thread::spawn(move || {
            for j in 0..100 {
                let mut v = l.lock().unwrap();
                v.push(Transaction {
                    id: w * 100 + j,
                    amount: ((w + j) % 100) as i32,
                });
            }
        }));
    }
    for w in writers {
        w.join().unwrap();
    }

    let v = ledger.lock().unwrap();
    let total: i32 = v.iter().map(|t| t.amount).sum();
    let expected: i32 = (0..10)
        .flat_map(|w| (0..100).map(move |j| (w + j) % 100))
        .sum();
    assert_eq!(v.len(), 1000, "账本应有 1000 条");
    assert_eq!(total, expected, "总额应等于理论值");
    let ids: Vec<usize> = v.iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 1000);
    println!("账本: {}/1000 条, 总额 {total}（理论值 {expected}）", v.len());
    println!("atomic_ledger 样例运行通过");
}