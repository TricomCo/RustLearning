//! 样例：同步 channel —— 有界缓冲与背压（第 23.3、23.4 节）
//! 运行：cargo run -p ch23 --bin sync_backpressure
//! 说明：sync_channel(n) 缓冲区固定为 n；满时 send 阻塞等消费者，天然限制生产速率。

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::sync_channel(1); // 缓冲容量 1

    thread::spawn(move || {
        tx.send(1).unwrap(); // 立即返回（有缓冲）
        println!("第 1 条已送出");
        tx.send(2).unwrap(); // 阻塞！缓冲已满，等 rx 消费后才返回
        println!("第 2 条已送出");
    });

    thread::sleep(Duration::from_millis(100));
    println!("消费前…");

    let first = rx.recv().unwrap();
    let second = rx.recv().unwrap();
    assert_eq!((first, second), (1, 2));
    println!("sync_backpressure 样例运行通过（收齐 {first}、{second}）");
}