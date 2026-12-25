# 第 25 章 · Tokio 与异步编程

> **本章目标**：掌握 Rust 异步的思维模型：`async/await`、`Future`、Tokio 运行时。为下一章的 Axum Web 框架打地基。
> 学完你将能：写 async 函数、await 并发、spawn tokio task、理解单线程 reactor 多线程 worker 的模型。

---

## 25.1 为什么 Rust 要 async

Rust 线程便宜但**不免费**：每个线程要有独立栈（默认 1~2MB），几千个线程就会吃掉内存。Web 服务器要挂海量 socket——**I/O 等待**时不该独占一个线程。

async 的核心理念：

> **遇到 I/O 等待时,主动让出 CPU,去执行其他就绪任务**——不用操作系统切换线程,零成本多路复用。

对照表：

| 语言 | 异步方案 |
|------|---------|
| C# | async/await + Task |
| Java | virtual threads / CompletableFuture |
| Go | goroutine（语言级） |
| Python | asyncio |
| **Rust** | **async/await + Tokio 运行时** |

Rust 吸收其精华却更轻：没有 runtime 内建（选 Tokio），`Future` 是零开销抽象，编译期决定状态机搭建。

> 本小节的完整样例位于 `temple/ch25`。只需一个 Tokio 依赖（打开 `full` features 即可获得 sleep/join/select 等全部工具）：

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

---

## 25.2 async fn 与 .await

### 25.2.1 基本形式

```rust
async fn fetch_page(url: &str) -> String {
    // 模拟网络请求
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    format!("<html>{url}</html>")
}

#[tokio::main]
async fn main() {
    let page = fetch_page("https://example.com").await;   // await 等待完成
    println!("{page}");
}
```

- `#[tokio::main]` 自动创建 Tokio runtime 并运行 async main。
- `.await` 暂停当前任务直到 Future 完成，期间 **不占线程**。

### 25.2.2 并发：join! 与 join_all

```rust
// fetch_page 定义复用 25.2.1，这里再贴一次，保证本块可单独跑
async fn fetch_page(url: &str) -> String {
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    format!("<html>{url}</html>")
}

async fn fetch_owned(url: String) -> String {
    fetch_page(&url).await
}

#[tokio::main]
async fn main() {
    // ① 固定数量：tokio::join! 是 tokio 自带宏，不需要额外依赖
    let (a, b) = tokio::join!(fetch_page("/a"), fetch_page("/b"));
    println!("{a} {b}");     // 两个 200ms 的任务，总耗时 ≈ 200ms，不是 400ms

    // ② 动态数量：spawn 成任务再逐个 await 聚合（本章样例 concurrent_join.rs 的做法）
    let urls = ["/a", "/b", "/c"];
    let mut handles = Vec::new();
    for u in urls {
        handles.push(tokio::spawn(fetch_owned(u.to_string())));   // spawn 要求 Future: 'static
    }
    let mut pages = Vec::new();
    for h in handles { pages.push(h.await.unwrap()); }
    assert_eq!(pages.len(), 3);
}
```

> 💡 并发性 = 同时发起等待；**总耗时以最长的那个为准**,而不是求和。
>
> 📌 想"不开新任务、同线程并发聚合一个迭代器里的 Future"，那是 `futures::future::join_all` 的活，**它不在 tokio 里**，要额外加 `futures = "0.3"`（或 `futures-util`）。本章样例为了不引第二个依赖，走的是上面 ② 的 spawn 聚合，效果等价、额外多一次任务调度。

---

## 25.3 spawn：把任务丢给 runtime

```rust
use tokio::task;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        // 后台任务
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        42
    });

    // 主任务继续做别的
    println!("先做点别的…");
    println!("任务返回: {}", handle.await.unwrap());
}
```

- `tokio::spawn` 类似线程 spawn,但**复用 runtime 的 worker 线程池**,可同时挂几万任务。
- `handle.await` 得到 `Result<T, JoinError>`。

### 对 .await 的认知升级

```
线程模型:   每个 "await 点" 可能切换操作系统线程(重)
Tokio 模型: 每个 await 点只在用户态切换任务(轻), 单 worker 同时跑多个任务
```

---

## 25.4 Tokio 的运行时模型

### 25.4.1 单线程 vs 多线程 runtime

```rust
// 默认：#[tokio::main] = 多线程 runtime（worker 线程数 = CPU 核数）
#[tokio::main]
async fn main() {
    println!("默认多线程 runtime");
}
```

要换单线程（适合低竞争 / 需要 `!Send` 局部状态），**只改属性，不能一个文件里写两个 `main`**：

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("单线程 runtime：所有任务在同一个线程上跑");
}
```

### 25.4.2 reactor + executor

Tokio = Executor（任务调度）+ Reactor（I/O 事件驱动）。

```text
┌──────────── task queue ────────────┐
│  task1  task2  task3 ...          │
└───────↑─────────────↑─────────────┘
   executor 轮询        reactor 收到 I/O 就绪通知
```

**关键概念**：
- `block_on`：阻塞当前线程去驱动任务。
- `spawn`：注册新任务（立即返回）。
- worker 线程数量默认 = CPU 核数。

> 与小技巧: 不要在 async 函数里做**长时间 CPU 计算**(会卡住所有任务);要 CPU 密集就 `tokio::task::spawn_blocking`(让它在专用线程池跑)。

```rust
/// 故意写成同步阻塞函数：它不返回 Future，只能扔进 spawn_blocking
fn compute_heavy() -> u64 {
    (1..=3_000_000u64).map(|i| i % 7).sum()
}

#[tokio::main]
async fn main() {
    // 注意：spawn_blocking 返回 JoinHandle，必须 .await 取结果
    let result = tokio::task::spawn_blocking(compute_heavy).await.unwrap();
    println!("CPU 结果 {result}");
}
```

---

## 25.5 异步最快的实践：把阻塞降到最低

```rust
async fn do_work() {
    // ❌ 不要: 在 async 里 std::fs::read_to_string(同步阻塞整个线程池)
    //   let data = std::fs::read_to_string("x.txt")?;

    // ✅ 要: 用 tokio::fs(异步版本) 或 spawn_blocking
    let data = tokio::fs::read_to_string("x.txt").await.unwrap();

    // 睡眠用 tokio::time::sleep, 不用 thread::sleep 阻塞 worker
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
}
```

| 场景 | 正确姿势 |
|------|---------|
| 网络/文件 I/O | `reqwest` / `tokio::fs`（异步） |
| CPU 密集 | `spawn_blocking`（独立线程池） |
| 定时 | `tokio::time::sleep` |
| 互斥 | `tokio::sync::Mutex`（异步友好的锁,非 std::sync） |

> ⚠️ 在 async 里用 `std::sync::Mutex` 的 `.lock().await` 会先睡眠——要知道用 `tokio::sync::Mutex` 或 `std`锁(短临界区可)。

---

## 🎯 本章实战 + 验收标准

**任务：并发抓取 N 个 URL**

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn fetch(url: &str) -> Result<String, String> {
    sleep(Duration::from_millis(200)).await;
    Ok(format!("内容来自 {url}"))
}

#[tokio::main]
async fn main() {
    let urls = ["/a", "/b", "/c", "/d"];
    let now = std::time::Instant::now();

    let mut tasks = vec![];
    for u in urls {
        tasks.push(tokio::spawn(fetch(u)));
    }
    let mut results = vec![];
    for t in tasks {
        results.push(t.await.unwrap().unwrap());
    }
    dbg!(now.elapsed());          // 约 200ms(并发) 而不是 800ms(串行)
    for r in results { println!("{r}"); }
}
```

**扩展任务**
1. 改成 `join_all` 风格。
2. 引入 `reqwest = { version = "0.12" }` 真抓任意 URL,比较顺序/并发时间差。
3. 给 fetch 加超时(提示:tokio::time::timeout)。

**验收标准**
1. `async fn` + `.await` 语法。
2. 并发 vs 串行的耗时直觉。
3. `tokio::spawn` 与 std::thread 的差别。
4. 知道何时用 spawn_blocking、何时用 tokio::sync。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘 #[tokio::main] | block_on 报错 | 属性宏建立 runtime |
| async 里同步 IO | 卡住所有任务 | 换 tokio::fs / spawn_blocking |
| 互斥锁 await | 阻塞 | 用 tokio::sync::Mutex |
| spawn 内部无法返回引用 | borrowed data | 数据要 owned/Arc |
| protocol 换版本 | 编译错 | 关注 tokio feature/reqwest 配对 |

---

## 本章小结

- async/await 让 I/O 等待不再占线程;Tokio 是事实上的运行时标准。
- `join!`/`spawn`/`spawn_blocking` 三兄弟处理不同任务形态。
- Reactor+Executor 模型:用户态任务切换、零成本多路复用。
- Web 服务(下一章)的底层就绪:axum handler 就是 async fn。

**进阶阅读**
- Tokio 官方书《Tokio Tutorial》
- Rust 语言圣经「async」

---

## 📁 本章可运行样例索引（temple/ch25）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch25 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `async_basic.rs` | async fn 与 .await 基本形式（第 25.2.1 节） | `cargo run -p ch25 --bin async_basic` |
| `concurrent_join.rs` | 并发 —— join! 与 join_all（第 25.2.2 节） | `cargo run -p ch25 --bin concurrent_join` |
| `spawn_tasks.rs` | spawn —— 把任务丢给 runtime（第 25.3 节） | `cargo run -p ch25 --bin spawn_tasks` |
| `spawn_blocking.rs` | spawn_blocking —— CPU 密集任务放进专用线程池（第 25.4.2/25.5 节） | `cargo run -p ch25 --bin spawn_blocking` |
| `fetch_timeout.rs` | 实战 —— 并发抓取 N 个 URL + 超时（第 25.5 节扩展任务 3） | `cargo run -p ch25 --bin fetch_timeout` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`sleep_ms()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. async 函数到底"单线程"吗?为什么快?（→25.1）
2. `.await` 期间线程在干嘛?（→25.2）
3. spawn_blocking 何时用?（→25.4.2/25.5）
4. 一个 async handler 内部做 5 秒 CPU 计算会有何问题?（→25.5,开放）