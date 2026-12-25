//! 样例：spawn —— 把任务丢给 runtime（第 25.3 节）
//! 运行：cargo run -p ch25 --bin spawn_tasks
//! 说明：tokio::spawn 复用 runtime worker 线程池，可挂海量任务；handle.await 得 Result。

use std::time::Duration;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        // 后台任务
        tokio::time::sleep(Duration::from_millis(100)).await;
        42
    });

    // 主任务继续做别的
    println!("先做点别的…");
    let ret = handle.await.expect("任务失败");
    assert_eq!(ret, 42);
    println!("spawn_tasks 样例运行通过（任务返回 {ret}）");
}