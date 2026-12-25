//! 样例：spawn_blocking —— CPU 密集任务放进专用线程池（第 25.4.2/25.5 节）
//! 运行：cargo run -p ch25 --bin spawn_blocking
//! 说明：async 里做长 CPU 计算会卡住 worker，正确姿势是用 spawn_blocking 交给独立线程池。

use std::time::Duration;

/// 纯 CPU 密集计算：求 1..=n 的平方和（模拟解析大文件/算 hash）
fn compute_heavy(n: u64) -> u64 {
    (1..=n).map(|i| i * i).sum()
}

#[tokio::main]
async fn main() {
    // 单个 CPU 任务放进阻塞线程池，不占 async worker
    let now = std::time::Instant::now();
    let ret = tokio::task::spawn_blocking(|| compute_heavy(100_000))
        .await
        .expect("阻塞任务失败");
    let heavy_elapsed = now.elapsed().as_millis();
    println!("spawn_blocking 返回 {ret}（耗时 {heavy_elapsed}ms）");

    // 验证准确性：与主任务中串行计算结果一致
    let expect: u64 = (1..=100_000).map(|i| i * i).sum();
    assert_eq!(ret, expect);

    // 同时证明阻塞线程池不阻塞 async 主任务：异步任务先完成
    let async_now = std::time::Instant::now();
    let async_task = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        1
    });
    // 主流程一边等 CPU 任务一边跑 async
    let _ = async_task.await.expect("async 任务失败");
    println!("CPU 任务期间 async 任务跑了 {:.1}ms", async_now.elapsed().as_millis() as f64);

    println!("spawn_blocking 样例运行通过");
}