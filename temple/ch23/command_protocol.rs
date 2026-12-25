//! 样例：所有权随消息转移 —— Command 枚举协议（第 23.1.3 节）
//! 运行：cargo run -p ch23 --bin command_protocol
//! 说明：Command 带全部数据在通道里流转，零共享、零锁；Shutdown 让消费者优雅退出。

use std::sync::mpsc;
use std::thread;

enum Command {
    Shutdown,
    Write { msg: String },
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut received = Vec::new();
        for cmd in rx {
            match cmd {
                Command::Write { msg } => {
                    println!("处理: {msg}");
                    received.push(msg);
                }
                Command::Shutdown => {
                    println!("关闭");
                    break;
                }
            }
        }
        received
    });

    tx.send(Command::Write { msg: String::from("hello") }).unwrap();
    tx.send(Command::Write { msg: String::from("world") }).unwrap();
    tx.send(Command::Shutdown).unwrap();
    drop(tx); // 不再需要的发送端立刻关闭

    let messages = handle.join().unwrap();
    assert_eq!(messages, vec!["hello", "world"]);
    println!("command_protocol 样例运行通过（{messages:?}）");
}