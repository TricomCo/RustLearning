//! 样例：实战 —— 流水线 + 简单聊天中心（第 23.4 节 + 本章实战）
//! 运行：cargo run -p ch23 --bin pipeline_chat
//! 说明：两段管道拼接 producer→processor→consumer，得到平方和 285；
//!       再实现双发送方聊天中心，用 Command + Exit 优雅退出。

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// 流水线：生产者→处理器→消费者
fn pipeline() -> i32 {
    let (tx_raw, rx_raw) = mpsc::channel();
    let (tx_out, rx_out) = mpsc::channel();

    let producer = thread::spawn(move || {
        for i in 0..10 {
            tx_raw.send(i).unwrap();
        }
        drop(tx_raw); // 明确结束生产
    });

    let processor = thread::spawn(move || {
        for v in rx_raw {
            tx_out.send(v * v).unwrap();
        }
        drop(tx_out);
    });

    let consumer = thread::spawn(move || {
        let mut sum = 0;
        for v in rx_out {
            sum += v;
        }
        sum
    });

    producer.join().unwrap();
    processor.join().unwrap();
    consumer.join().unwrap()
}

/// 简单聊天中心（双发一收）
fn chat_center() -> Vec<String> {
    enum ChatMsg {
        Msg(String),
        Exit,
    }

    let (tx, rx) = mpsc::channel();
    let tx2 = tx.clone();

    let thread_a = thread::spawn(move || {
        for i in 1..=3 {
            tx.send(ChatMsg::Msg(format!("甲: 第 {i} 条"))).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
        tx.send(ChatMsg::Exit).unwrap(); // 触发优雅退出
    });
    let thread_b = thread::spawn(move || {
        for i in 1..=3 {
            tx2.send(ChatMsg::Msg(format!("乙: 第 {i} 条"))).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    });

    let mut log = Vec::new();
    for msg in rx {
        match msg {
            ChatMsg::Msg(s) => log.push(s),
            ChatMsg::Exit => {
                println!("Exit 消息到达，聊天中心关闭");
                break;
            }
        }
    }
    thread_a.join().unwrap();
    thread_b.join().unwrap();
    log
}

fn main() {
    let total = pipeline();
    assert_eq!(total, 285); // 0²+1²+…+9²
    println!("流水线平方和: {total}");
    assert_eq!(total, 285);

    let log = chat_center();
    assert_eq!(log.len(), 6, "两线程各 3 条共 6 条");
    println!("pipeline_chat 样例运行通过（{log:?}）");
}