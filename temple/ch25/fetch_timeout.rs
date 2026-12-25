//! 样例：实战 —— 并发抓取 N 个 URL + 超时（第 25.5 节扩展任务 3）
//! 运行：cargo run -p ch25 --bin fetch_timeout
//! 说明：tokio::spawn 并发发起多个"网络请求"（模拟）；
//!       给每个 fetch 套 tokio::time::timeout，慢请求 200ms 即中止，不拖累整体。

use std::time::Duration;

/// 模拟网络抓取：sleep 表示 I/O 等待；内部自带 200ms 超时
async fn fetch(url: &str) -> Result<String, String> {
    let delay = if url.contains("slow") { 400 } else { 80 };
    let sleep = tokio::time::sleep(Duration::from_millis(delay));
    match tokio::time::timeout(Duration::from_millis(200), sleep).await {
        Ok(_) => Ok(format!("内容来自 {url}")),
        Err(_) => Err(format!("{url} 超时(200ms)")),
    }
}

#[tokio::main]
async fn main() {
    let urls = ["/a", "/b", "/c", "/slow"]; // 最后一个很慢，将被超时中止
    let now = std::time::Instant::now();

    // 并发发起全部请求
    let mut tasks = Vec::new();
    for u in urls {
        tasks.push(tokio::spawn(fetch(u)));
    }

    // 逐个聚合
    let mut results = Vec::new();
    for t in tasks {
        let html = t.await.expect("任务 panic").unwrap_or_else(|e| e);
        results.push(html);
    }

    let elapsed = now.elapsed().as_millis();
    println!("总耗时: {elapsed}ms（并发+超时后应 ~200ms 而非 400+ms 串行）");
    println!("结果: {results:?}");

    // 并发核心断言
    assert!(elapsed < 250, "最慢请求被超时截断在 200ms，总耗时不超过 ~200ms");
    assert_eq!(results.len(), 4);
    assert!(results[0].contains("/a"));
    assert!(results[3].contains("超时"), "slow 请求应因超时失败，实际: {}", results[3]);
    println!("fetch_timeout 样例运行通过");
}