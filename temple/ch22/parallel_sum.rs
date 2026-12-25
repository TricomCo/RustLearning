//! 样例：实战 —— 并行求和（第 22 章实战任务）
//! 运行：cargo run -p ch22 --bin parallel_sum
//! 说明：把大数组按 chunk 切分，每块独立线程求和，join 收集结果再合并。分块独立数据 → 直接 move，零管道。

use std::thread;

/// 并行求和：把 numbers 分成 threads 块，每块一个 `.to_vec()` move 进线程
fn parallel_sum(numbers: &[i32], threads: usize) -> i32 {
    // 边界保护：空数组不启动任何线程（否则 div_ceil 得 0，step_by(0) 会 panic）
    if numbers.is_empty() {
        return 0;
    }
    let chunk = numbers.len().div_ceil(threads);
    let mut handles = vec![];

    for i in (0..numbers.len()).step_by(chunk) {
        let slice = numbers[i..i + chunk.min(numbers.len() - i)].to_vec();
        let total = thread::spawn(move || slice.iter().sum::<i32>());
        handles.push(total);
    }
    handles.into_iter().map(|h| h.join().expect("子线程 panic")).sum()
}

fn main() {
    let v: Vec<i32> = (1..=1000).collect();

    // 与单线程结果一致 = 500500
    let seq: i32 = v.iter().sum();
    let par = parallel_sum(&v, 4);
    assert_eq!(seq, 500_500);
    assert_eq!(par, seq);

    // 边界：chunk 大于 len 或者线程数超长也能正确
    assert_eq!(parallel_sum(&v, 200), seq);
    assert_eq!(parallel_sum(&[], 4), 0);

    println!("parallel_sum 样例运行通过（1..=1000 并行求和 = {par}）");
}