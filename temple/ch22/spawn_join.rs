//! 样例：spawn 创建线程 + join 等待（第 22.1 节）
//! 运行：cargo run -p ch22 --bin spawn_join
//! 说明：spawn 返回 JoinHandle，join 阻塞等待子线程结束（类比 C# Task.Wait / Java join）。

use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("子线程: {i}");
            thread::sleep(Duration::from_millis(10));
        }
        42 // 子线程返回值
    });

    for i in 1..=2 {
        println!("主线程: {i}");
        thread::sleep(Duration::from_millis(10));
    }

    // join: 等待子线程完成，拿到其返回值（Result<42, PanicInfo>）
    let ret = handle.join().expect("子线程 panic");
    assert_eq!(ret, 42);

    println!("spawn_join 样例运行通过（子线程返回值 {ret}）");
}