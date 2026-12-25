# 第 23 章 · 消息传递：mpsc 与 channel

> **本章目标**：掌握 Rust 标准库的通道 `mpsc`，体会 Go 语言那句"不要通过共享内存来通信，而要通过通信来共享内存"的理念，并把这条哲学落成跨线程解耦的代码。
> 学完你将能：用 channel 在线程间收发数据；创建多发送方；理解 Sender/Receiver 的所有权语义；区分 mpsc 与 mpmc。

---

## 23.1 mpsc：多个生产者、单个消费者

### 23.1.1 基本：一对一的管道

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();     // tx: Sender<i32>, rx: Receiver<i32>

    // 发送方线程
    thread::spawn(move || {
        tx.send(42).unwrap();           // 把 42 送进管道（所有权转移给管道）
    });

    // 主线程接收
    let received = rx.recv().unwrap();  // 阻塞等待
    println!("收到: {received}");
}
```

- `channel()` 返回 `(Sender, Receiver)`。
- `tx.send(v)` 把值 move 进管道；`rx.recv()` 阻塞直到拿到值（像 C# `BlockingCollection`/Java `ArrayBlockingQueue`）。

### 23.1.2 迭代接收与多发送方

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();               // 克隆发送方能得到第二个发送端
    thread::spawn(move || {
        for i in 0..5 {
            tx1.send(i).unwrap();
            thread::sleep(Duration::from_millis(30));
        }
    });
    thread::spawn(move || {
        for i in 100..103 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(30));
        }
    });

    // 用 for 迭代接收（自动处理 closed 状态; 所有发送方被 drop 后循环结束）
    for received in rx {
        println!("拿到: {received}");
    }
}
```

> 💡 `drop(tx)`（或全部发送端 drop）后，`rx` 迭代见 `None` → for 循环自动退出。所以**长活的 receiver 一定记得 "让发送方先死亡"**。

### 23.1.3 所有权随消息转移

```rust
use std::sync::mpsc;
use std::thread;

enum Command {
    Shutdown,
    Write { msg: String },
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        for cmd in rx {
            match cmd {
                Command::Write { msg } => println!("处理: {msg}"),
                Command::Shutdown => { println!("关闭"); break; }
            }
        }
    });

    tx.send(Command::Write { msg: String::from("hello") }).unwrap();
    tx.send(Command::Write { msg: String::from("world") }).unwrap();
    tx.send(Command::Shutdown).unwrap();
    drop(tx);
    handle.join().unwrap();
}
```

> ✨ 亮点：**`Command` 带着全部数据在通道里流转，整个过程零共享、零锁**。这正是 Rust 哲学——所有权随消息一起走。

---

## 23.2 消息 vs 共享内存 vs 锁

| 方案 | Rust 写法 | 锁竞争 | 死锁风险 |
|------|----------|--------|---------|
| 消息传递 | `mpsc` channel | 无锁（队列内部有锁，但事件级） | 低（发送端主动关闭） |
| 共享可变 | `Arc<Mutex<T>>` | 每个访问都要抢 | 中（忘释放/环形等待） |
| 共享只读 | `Arc<T>` | 无 | 无 |

> 经验：**能消息传递就消息传递**；共享状态尽量收敛成"单个互斥对象 + 明确分工"。

---

## 23.3 同步 channel：有界版 `sync_channel`

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

let (tx, rx) = mpsc::sync_channel(1);   // 缓冲区容量 1（有界队列）
thread::spawn(move || {
    tx.send(1).unwrap();                 // 立即(有缓冲)
    tx.send(2).unwrap();                 // 阻塞! 因为缓冲满, 等 rx 消费
});

thread::sleep(Duration::from_millis(200));
println!("消费前…");
println!("收到: {}", rx.recv().unwrap());
println!("收到: {}", rx.recv().unwrap());
```

用途：生产-消费的**背压**（Backpressure）控制——缓冲区满了, 生产者自然阻塞, 不会无限膨胀。

---

## 23.4 实战：流水线（producer → processor → consumer）

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // 两段管道
    let (tx_raw, rx_raw) = mpsc::channel();
    let (tx_out, rx_out) = mpsc::channel();

    // 生产者：给一批数字
    let producer = thread::spawn(move || {
        for i in 0..10 { tx_raw.send(i).unwrap(); }
        drop(tx_raw);      // 明确结束
    });

    // 处理器：平方并继续传
    let processor = thread::spawn(move || {
        for v in rx_raw {
            tx_out.send(v * v).unwrap();
        }
        drop(tx_out);
    });

    // 消费者：收集结果
    let consumer = thread::spawn(move || {
        let mut sum = 0;
        for v in rx_out {
            sum += v;
        }
        sum
    });

    producer.join().unwrap();
    processor.join().unwrap();
    let total = consumer.join().unwrap();
    println!("平方和: {total}");       // 285
}
```

---

## 🎯 本章实战 + 验收标准

**任务：简单聊天中心（双发一收）**

1. 起 2 个发送线程（互相斗嘴，各发 3 条）。
2. 主线程 `rx` 用 for 循环打印所有消息。
3. 用 `Command` 枚举加入 `Exit` 消息让 dispatcher 优雅退出。

**扩展任务**
1. 用 `sync_channel(2)` 观察阻塞时机（打印日志看发送方是否"卡住"）。
2. 让 receiver 用 `try_recv()` 做非阻塞轮询。

**验收标准**
1. `mpsc` 的全名（**m**ulti-**p**roducer **s**ingle-**c**onsumer）与 `channel` / `send` / `recv` 三件套。
2. Sender 克隆得到多个发送方的意义。
3. drop(Sender) 的作用。
4. 用"命令枚举"设计协议的方法。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| recv 死等 | recv() 卡住 | 发送端是否 drop？用 try_recv/超时 |
| 发送端没 drop | for 循环不结束 | 明确 drop(tx) 或结构化生命周期 |
| 多个线程想复用同一个 `tx` | `use of moved value: tx` | 每个线程先 `tx.clone()` 再 `move` 进闭包 |
| 忘处理错误 | send 后 panic | send/recv 返回 Result, 用 ? 或 match |

---

## 本章小结

- `mpsc` = 多生产者单消费者通道；`send`/`recv`/`try_recv`/`sync_channel`。
- 所有权随消息管道流动 → 免锁、免共享。
- `drop(tx)` 优雅关闭通道，for 迭代自动退出。
- 队列消息 = "不要共享内存，用通信共享"。

**进阶阅读**
- The Rust Book 第 16.2 节
- `std::sync::mpsc` 文档

---

## 📁 本章可运行样例索引（temple/ch23）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch23 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `one_channel.rs` | 一对一的管道（第 23.1.1 节） | `cargo run -p ch23 --bin one_channel` |
| `multi_sender.rs` | 多发送方 + 迭代接收（第 23.1.2 节） | `cargo run -p ch23 --bin multi_sender` |
| `command_protocol.rs` | 所有权随消息转移 —— Command 枚举协议（第 23.1.3 节） | `cargo run -p ch23 --bin command_protocol` |
| `sync_backpressure.rs` | 同步 channel —— 有界缓冲与背压（第 23.3、23.4 节） | `cargo run -p ch23 --bin sync_backpressure` |
| `pipeline_chat.rs` | 实战 —— 流水线 + 简单聊天中心（第 23.4 节 + 本章实战） | `cargo run -p ch23 --bin pipeline_chat` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`chat_center()`, `pipeline()`
- 结构体：—
- 枚举：`ChatMsg`
- trait：—


## ✅ 本章自测

1. mpsc 中"m"、"p"、"s"、"c"分别是什么？（→23.1）
2. 什么时候 for in rx 会停？（→23.1.2）
3. sync_channel 解决什么问题？（→23.3）
4. "消息传递 vs 共享锁"你更倾向哪种？为什么？（→23.2, 开放）