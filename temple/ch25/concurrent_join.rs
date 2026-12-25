//! 样例：并发 —— join! 与 join_all（第 25.2.2 节）
//! 运行：cargo run -p ch25 --bin concurrent_join
//! 说明：join! 同时 await 多个 Future，总耗时以最长者为准而非求和；
//!       join_all 处理动态数量的 Future 列表。

use std::time::Duration;

async fn sleep_ms(ms: u64) -> u64 {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    ms
}

#[tokio::main]
async fn main() {
    let now = std::time::Instant::now();

    // join!：元组形式并行等待两个
    let (a, b) = tokio::join!(sleep_ms(150), sleep_ms(100));
    assert_eq!((a, b), (150, 100));
    let join_elapsed = now.elapsed().as_millis();
    println!("join! 总耗时 {join_elapsed}ms（应 ~150ms 而非 250ms）");
    assert!(join_elapsed < 200, "并行总耗时应约等于最长任务");

    // 手动 join_all：把 Future 逐个 spawn 进 runtime 后再 await 聚合（真正并发）
    let now2 = std::time::Instant::now();
    let mut handles = Vec::new();
    for i in 0..4 {
        handles.push(tokio::spawn(sleep_ms(50 + (i % 2) * 40))); // 50, 90, 50, 90
    }
    let mut outs = Vec::new();
    for h in handles {
        outs.push(h.await.unwrap());
    }
    let all_elapsed = now2.elapsed().as_millis();
    assert_eq!(outs, vec![50, 90, 50, 90]);
    println!("4 任务并发总耗时 {all_elapsed}ms（应 ~90ms）");
    assert!(all_elapsed < 130, "并行总耗时约等于最长任务 ~90ms");

    println!("concurrent_join 样例运行通过（并发省去重复等待）");
}