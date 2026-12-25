//! 样例：async fn 与 .await 基本形式（第 25.2.1 节）
//! 运行：cargo run -p ch25 --bin async_basic
//! 说明：#[tokio::main] 自动创建 runtime；.await 期间不占线程。

use std::time::Duration;

async fn fetch_page(url: &str) -> String {
    // 模拟网络请求：非阻塞等待，期间让出线程
    tokio::time::sleep(Duration::from_millis(200)).await;
    format!("<html>{url}</html>")
}

#[tokio::main]
async fn main() {
    let page = fetch_page("https://example.com").await; // await 等待完成
    assert!(page.starts_with("<html>"));
    println!("async_basic 样例运行通过（{page}）");
}