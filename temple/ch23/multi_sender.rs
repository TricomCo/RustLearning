//! 样例：多发送方 + 迭代接收（第 23.1.2 节）
//! 运行：cargo run -p ch23 --bin multi_sender
//! 说明：克隆 Sender 得到多个发送端；for in rx 自动处理 closed，全部发送端 drop 后循环结束。

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone(); // 克隆出第二个发送端
    let h1 = thread::spawn(move || {
        for i in 5..8 {
            tx1.send(i).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    });
    let h2 = thread::spawn(move || {
        for i in 100..103 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    });

    // for 迭代接收：所有发送方被 drop 后循环自动结束
    let mut got = Vec::new();
    for received in rx {
        got.push(received);
    }
    h1.join().unwrap();
    h2.join().unwrap();

    got.sort_unstable();
    assert_eq!(got, vec![5, 6, 7, 100, 101, 102]);
    println!("multi_sender 样例运行通过（6 条消息全部收到: {got:?}）");
}