//! 样例：一对一的管道（第 23.1.1 节）
//! 运行：cargo run -p ch23 --bin one_channel
//! 说明：channel() 返回 (Sender, Receiver)；tx.send 把值 move 进管道，rx.recv 阻塞等待。

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel(); // tx: Sender<i32>, rx: Receiver<i32>

    // 发送方线程
    thread::spawn(move || {
        tx.send(42).unwrap(); // 所有权转移给管道
    });

    // 主线程接收（阻塞等待）
    let received = rx.recv().unwrap();
    assert_eq!(received, 42);
    println!("one_channel 样例运行通过（收到 {received}）");
}