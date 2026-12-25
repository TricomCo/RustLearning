//! 样例：扩展 —— Instant 耗时对比 + abort 取消 + 元组 move 双数据（第 22 章扩展任务 1~3）
//! 运行：cargo run -p ch22 --bin thread_ext

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// 用大数组对比单线程与多线程耗时
fn time_compare() {
    let data: Vec<i64> = (1..=2_000_000).map(|n| n * n).collect();

    let start = Instant::now();
    let seq: i64 = data.iter().sum();
    let seq_ms = start.elapsed().as_millis();

    // 分 4 块并行求和
    let chunk = data.len().div_ceil(4);
    let mut handles = vec![];
    for i in (0..data.len()).step_by(chunk) {
        let slice = data[i..i + chunk.min(data.len() - i)].to_vec();
        handles.push(thread::spawn(move || slice.iter().sum::<i64>()));
    }
    let start = Instant::now();
    let par: i64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    let par_ms = start.elapsed().as_millis();

    assert_eq!(seq, par);
    println!("单线程 {seq_ms}ms, 4 线程 {par_ms}ms（结果一致 {par}）");
}

/// 取消线程：用 Arc<AtomicBool> 标志做协作式停止（比 abort 更可控、可安全释放资源）
/// 说明：早期版本的 `handle.abort()` 可硬杀线程，但无法运行析构；
///       Rust 规范做法是“睡眠/轮询 + 标志位”协作退出。
fn abort_demo() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let stop = Arc::new(AtomicBool::new(false));
    let s = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        loop {
            if s.load(Ordering::Relaxed) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
    });
    thread::sleep(Duration::from_millis(50));
    stop.store(true, Ordering::Relaxed); // 通知线程停止

    let r = handle.join();
    assert!(r.is_ok(), "协作式取消返回 Ok");
    println!("abort_demo 通过：线程已被协作式取消（标志位模式）");
}

/// 元组 move：一次往线程传两个数据
fn tuple_move() {
    let a = String::from("hello");
    let b = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        println!("子线程拿到 a={a}, b 求和={}", b.iter().sum::<i32>());
        (a, b)
    });
    let (a2, b2) = handle.join().unwrap();
    assert_eq!(a2, "hello");
    assert_eq!(b2, vec![1, 2, 3]);
    println!("tuple_move 通过：数据回到主线程");
}

fn main() {
    time_compare();
    abort_demo();
    tuple_move();
    println!("thread_ext 样例运行通过");
}