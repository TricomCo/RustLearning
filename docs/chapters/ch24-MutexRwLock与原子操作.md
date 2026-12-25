# 第 24 章 · 锁、互斥体与原子操作深度

> **本章目标**：在上一章共享状态基础上,掌握 `Mutex`、`RwLock`、原子类型(`AtomicUsize` 等),以及`Mutex` 保护结构体的模式。学会抵抗"死锁"这个并发的头号刺客。
> 学完你将能：用 Mutex 包装复杂数据、用 RwLock 做读写分离、用原子计数器替代锁、识别死锁场景并修复。

---

## 24.1 Mutex<T>：互斥锁

### 24.1.1 概念与 API

`Mutex<T>` 让一个数据在任一时刻只被一个线程拥有其可变访问权。获取锁 = `lock()`，得到 `MutexGuard<T>`（解锁借助 Drop 自动完成）：

```rust
use std::sync::{Arc, Mutex};

let data = Arc::new(Mutex::new(vec![1, 2, 3]));

let data2 = Arc::clone(&data);
std::thread::spawn(move || {
    let mut v = data2.lock().unwrap();   // 阻塞直到拿到锁
    v.push(4);                           // MutexGuard 实现 DerefMut，直接当 &mut Vec 用
});                                       // guard 在块结束自动释放(unlock)

// 主线程稍后再读
std::thread::sleep(std::time::Duration::from_millis(10));
if let Ok(v) = data.lock() {
    println!("{:?}", *v);
}
```

- `lock()` 返回 `LockResult<MutexGuard<T>>`；被中毒(poisoned)时返回 Err。
- **guard 在作用域结束自动 drop 释放锁**——不用手动 unlock,杜绝"忘解锁"。

### 24.1.2 锁中毒 (Poisoning)

```rust
use std::sync::{Arc, Mutex};

fn main() {
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let h = std::thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g += 1;
        panic!("在锁里 panic");     // 持锁期间 panic → 锁被"污染"
    });
    let _ = h.join();               // panic 被 join 收走，进程不退出

    // 主线程尝试再锁：此时返回 Err(PoisonError)
    match m.lock() {
        Ok(g) => println!("获得锁, 值 {}", *g),
        Err(poison) => {
            let g = poison.into_inner();   // 你决定是否信任内部数据
            println!("锁被污染, 内部值: {}", *g);
        }
    }
}
```

> 语义：如果线程在持锁期间 panic,锁进入"中毒"状态,后续 lock() 返回 Err。这是**安全设计**:异常时你不会用到"半写"的数据,而是得到明确的 Err 提示。`into_inner()` 选择性信任。

---

## 24.2 死锁：并发头号刺客

### 24.2.1 死锁发生条件(四个条件缺一不可)

1. 互斥：每个锁只能被一个线程持有
2. 持有并等待：拿着锁 A 想拿锁 B
3. 不可剥夺：别人不能抢你的锁
4. 循环等待：A 等 B, B 等 A

### 24.2.2 Rust 中如何产生(代码地雷)

```rust
use std::sync::Mutex;

fn main() {
    let a = Mutex::new(1);
    let b = Mutex::new(2);
    let ga = a.lock().unwrap();
    // 在线程中还想拿 b... 而另一个线程 b 锁着等 a → 死锁
    // let gb = b.lock().unwrap();   // 若在另一个线程里已持有b再等a, 这里就卡死
    println!("拿完 a 了");
    drop(ga);
}
```

### 24.2.3 防死锁策略

| 策略 | 做法 |
|------|------|
| **同一顺序取锁** | 所有线程按资源编号从小到大 lock,统一顺序 |
| 减少持锁时间 | 快速释放, 避免在持锁时做慢 IO |
| 超时取锁 | `try_lock()` + 超时重试(业务自旋) |
| 最小化锁的数量 | 能一处加锁不两处 |
| 用消息传递 | 能 channel 的用 channel（第23章） |

标准库提供 `try_lock()`：拿不到立即返回 Err,不会阻塞 → 加上重试逻辑打破等待。

```rust
let data = std::sync::Mutex::new(Vec::new());
if let Ok(mut g) = data.try_lock() {
    g.push(1);
} else {
    println!("锁忙, 跳过本次");
}
```

---

## 24.3 RwLock<T>：读写分离锁

当"读多写少"时,互斥锁让所有读者排队 ——浪费。`RwLock` 允许多个读者并行, 写者独占：

```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

let cache: Arc<RwLock<HashMap<String, i32>>> = Arc::new(RwLock::new(HashMap::new()));

// 读路径(无阻塞、可并行)
let reader = Arc::clone(&cache);
std::thread::spawn(move || {
    let map = reader.read().unwrap();      // 返回 RwLockReadGuard
    if let Some(v) = map.get("key") {
        println!("读: {v}");
    }
});

// 写路径(独占)
let writer = Arc::clone(&cache);
std::thread::spawn(move || {
    let mut map = writer.write().unwrap(); // RwLockWriteGuard
    map.insert(String::from("key"), 42);   // 键类型是 String，别直接塞 &str
});
```

| | `Mutex<T>` | `RwLock<T>` |
|---|---|---|
| 并发读 | ❌ 串行 | ✅ 可并行 |
| 并发写 | ❌ | ❌ |
| 读-写 互斥 | ✅ | ✅ |
| 公平性 | 标准库不保证（各平台实现不同） | 不保证；写者可能被源源不断的读者饿住 |
| 适用 | 写多/短临界区 | 读多写少(缓存/配置) |

> 对照：C# `ReaderWriterLockSlim`、Java `ReentrantReadWriteLock`、Go `sync.RWMutex` 都是同一思想。

---

## 24.4 原子类型：无锁计数器

`AtomicUsize/AtomicI32/AtomicBool` 等在硬件层面保证"整型上的原子操作"。

```rust
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

let counter = Arc::new(AtomicUsize::new(0));
let mut handles = vec![];

for _ in 0..8 {
    let c = Arc::clone(&counter);
    handles.push(std::thread::spawn(move || {
        c.fetch_add(1, Ordering::Relaxed);   // 原子加(无需锁)
    }));
}
for h in handles { h.join().unwrap(); }
println!("计数: {}", counter.load(Ordering::Relaxed));  // 8
```

`Ordering`(内存序)大原则：

| 场景 | 建议 |
|------|------|
| 计数器/标志 | `Relaxed`(吞吐最大) |
| 读后还要做别的依赖 | `Acquire`/`Release` |
| 全局令牌同步 | `SeqCst`(最严格,慢) |

> ⚠️ 原子**只保证那个整数操作本身原子**；多步"读-算-写"的复合操作仍需锁或用 `compare_exchange` 循环。

### CAS(Compare-And-Swap)无锁实现"单例/只跑一次"

```rust
use std::sync::atomic::{AtomicBool, Ordering};

static INIT: AtomicBool = AtomicBool::new(false);

fn init_once() {
    if INIT.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok() {
        println!("真正初始化一次");
    } else {
        println!("已初始化过, 跳过");
    }
}
```

---

## 24.5 实战：多线程共享"排行榜"(RwLock) + 无锁计数器

```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock, atomic::{AtomicUsize, Ordering}};
use std::thread;

fn main() {
    let scores: Arc<RwLock<HashMap<String, u32>>> = Arc::new(RwLock::new(HashMap::new()));
    let tx_count = Arc::new(AtomicUsize::new(0));

    // 多写者
    let mut writers = vec![];
    for i in 0..4 {
        let s = Arc::clone(&scores);
        let t = Arc::clone(&tx_count);
        writers.push(thread::spawn(move || {
            for j in 0..100 {
                let mut map = s.write().unwrap();
                map.insert(format!("p{i}"), j);
                t.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for w in writers { w.join().unwrap(); }

    println!("总写次数: {}", tx_count.load(Ordering::Relaxed));
    let map = scores.read().unwrap();
    for (k, v) in map.iter() { println!("{k}: {v}"); }
}
```

---

## 🎯 本章实战 + 验收标准

**任务：账本系统(并发版)**

1. 共享 `Mutex<Vec<Transaction>>`(每条 `{id, amount}`)。
2. 10 个线程各加 100 笔(amount 取随机)。
3. 主线程等待后统计总数。
4. 用 RwLock 再实现一版读多写少场景的"配置缓存"。

**扩展任务**
1. 实现 CountDownLatch 等价(用原子计数 + channel)的任务分派。
2. 对比 Mutex 与 RwLock 在同规模读写下的锁竞争差异。

**验收标准**
1. Mutex 的获取/释放模型。
2. 死锁四要素与三条以上预防策略。
3. RwLock 何时用。
4. 原子 vs 锁的取舍。

---

## ⚠️ 常见陷阱速查

| 陷阱 | 现象 | 原理与解法 |
|------|------|-----------|
| 忘 guard 作用域 | 锁持太久/死锁 | 用 block 收窄临界区 |
| 持锁等待另一个 | 死锁 | 统一取锁顺序/try_lock |
| RwLock 写者饥饿 | 写操作迟迟拿不到锁 | 标准库没有 fairness 开关：改用 `Mutex`、加限流，或换 `parking_lot` 的 `RwLock`（同样不保证公平） |
| 原子复合操作 | 数据错 | 用 compare_exchange 或锁 |
| 锁中 panic | 锁中毒 | 处理 Err / 用 try_lock |

---

## 本章小结

- `Mutex`:互斥, guard 自动释放;锁中毒要处理。
- 死锁:四元素 + 统一顺序/少持锁/try_lock/消息传递。
- `RwLock`:读多写少的读写分离;注意饥饿。
- 原子类型:简单计数/标志够用时别上锁,性能更好。

**进阶阅读**
- The Rust Book 第 16.3 节
- Rust 语言圣经「并发基石」

---

## 📁 本章可运行样例索引（temple/ch24）

本章共 5 个样例，均已通过编译、clippy 与运行断言，可对照正文直接复制运行，或在此工作区执行：

```bash
cd temple && cargo run -p ch24 --bin <样例名>
```

| 样例 | 演示内容 | 运行命令 |
|------|---------|---------|
| `mutex_basic.rs` | Mutex<T> 基础 —— 互斥与走开的 guard 自动释放（第 24.1.1 节） | `cargo run -p ch24 --bin mutex_basic` |
| `poisoning.rs` | 锁中毒（Poisoning）与恢复（第 24.1.2 节） | `cargo run -p ch24 --bin poisoning` |
| `deadlock_prevent.rs` | 防死锁 —— 统一取锁顺序 + try_lock 非阻塞（第 24.2 节） | `cargo run -p ch24 --bin deadlock_prevent` |
| `rwlock_cache.rs` | RwLock<T> 读写分离 —— 读多写少的配置缓存（第 24.3 节 + 实战任务 4） | `cargo run -p ch24 --bin rwlock_cache` |
| `atomic_ledger.rs` | 实战 —— 账本系统（Atomic 计数器 + Mutex<Vec<Transaction>>）与 CAS（第 24.4~24.5 节） | `cargo run -p ch24 --bin atomic_ledger` |

### 🔗 样例接口速览

> 以下接口在样例源码中出现、但正文未单独提及，列出便于照源码对照定位：

- 函数：`transfer()`
- 结构体：—
- 枚举：—
- trait：—


## ✅ 本章自测

1. MutexGuard 什么时候解锁?（→24.1）
2. 锁中毒是什么?怎么办?（→24.1.2）
3. 死锁四元素哪四个?（→24.2.1）
4. RwLock 和 Mutex 适用场景(举缓存/计数器为例)。（→24.3/24.4）