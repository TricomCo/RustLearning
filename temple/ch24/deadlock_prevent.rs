//! 样例：防死锁 —— 统一取锁顺序 + try_lock 非阻塞（第 24.2 节）
//! 运行：cargo run -p ch24 --bin deadlock_prevent
//! 说明：死锁四要素之一"循环等待"被"两把锁始终按同一顺序取"破掉；
//!       try_lock 拿不到立即返回 Err，可做超时重试或跳过。

use std::sync::{Arc, Mutex};
use std::thread;

/// 转账：所有人 先锁小 id 后锁大 id（统一顺序），杜绝循环等待；
/// 注意锁的先后与"谁扣钱谁加钱"是两回事，扣减方向固定为 from→to。
fn transfer(
    from: &Arc<Mutex<i64>>,
    to: &Arc<Mutex<i64>>,
    from_id: u32,
    to_id: u32,
    amount: i64,
) {
    // 按 id 升序决定加锁顺序；first_is_from 记录第一个拿到的锁对应的是扣钱方还是加钱方
    let (first_lock, second_lock, first_is_from) = if from_id < to_id {
        (from, to, true)
    } else {
        (to, from, false)
    };
    let mut g1 = first_lock.lock().unwrap();
    {
        let mut g2 = second_lock.lock().unwrap();
        if first_is_from {
            *g1 -= amount;
            *g2 += amount;
        } else {
            *g2 -= amount;
            *g1 += amount;
        }
    } // g2 先释放
    // 同时释放
}

fn main() {
    let a = Arc::new(Mutex::new(100i64));
    let b = Arc::new(Mutex::new(100i64));

    let mut hands = vec![];
    for i in 0..100 {
        let a1 = Arc::clone(&a);
        let b1 = Arc::clone(&b);
        // 一半从 a→b，一半从 b→a；顺序统一由 transfer 内部保证
        if i % 2 == 0 {
            hands.push(thread::spawn(move || {
                transfer(&a1, &b1, 1, 2, 1);
            }));
        } else {
            hands.push(thread::spawn(move || {
                transfer(&b1, &a1, 2, 1, 1);
            }));
        }
    }
    for h in hands {
        h.join().unwrap();
    }

    assert_eq!(*a.lock().unwrap(), 100);
    assert_eq!(*b.lock().unwrap(), 100);

    // try_lock：拿不到立即返回 Err，不阻塞
    let data = Arc::new(Mutex::new(vec![1u8]));
    let d2 = Arc::clone(&data);
    let holder = thread::spawn(move || {
        let _g = d2.lock().unwrap();
        thread::sleep(std::time::Duration::from_millis(30));
    });
    thread::sleep(std::time::Duration::from_millis(5));
    let skipped = match data.try_lock() {
        Ok(mut g) => {
            g.push(2);
            false
        }
        Err(_) => true, // 锁忙，跳过本次
    };
    holder.join().unwrap();
    let _ = skipped;
    println!("deadlock_prevent 样例运行通过（100 次往返转账无死锁，收支平衡）");
}