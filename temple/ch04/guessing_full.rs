//! 样例：猜数字完整版 —— 轮次计数 + 分数 + quit 早退（第 4 章实战任务）
//! 运行：cargo run -p ch04 --bin guessing_full
//! 说明：secret 固定为 42，输入固定为 ["30","50","abc","42","quit"]，
//! 用非交互 Reader 驱动，任何一步输错立刻由 assert 拦截。

use rand::RngExt;
use std::io::{self, BufRead};

fn main() {
    // 真实随机数演示（文档 4.3 节）：rand 0.10 的现代 API（`RngExt` 提供 `random_range`）
    let secret_real: u32 = rand::rng().random_range(1..=100);
    assert!((1..=100).contains(&secret_real));

    // 可复现的固定 secret，用于断言游戏逻辑
    let secret = 42u32;
    let fake_input: &[u8] = b"30\n50\nabc\n42\nquit\n";
    let mut reader = io::BufReader::new(fake_input);

    println!("🎮 猜数字游戏 1~100（答案被你们内部间谍泄露了：{secret}）");
    let mut attempts = 0;
    let mut finished = false;

    loop {
        print!("请输入(quit 退出)> ");
        io::Write::flush(&mut io::stdout()).ok();

        let mut guess = String::new();
        if reader.read_line(&mut guess).expect("读取失败") == 0 {
            break; // EOF
        }
        let trimmed = guess.trim();

        if trimmed == "quit" {
            if finished {
                println!("已退出游戏");
                break;
            } else {
                println!("还没猜中就想跑? 再给你一次机会!");
                continue;
            }
        }

        let guess: u32 = match trimmed.parse() {
            Ok(n) => n,
            Err(_) => {
                println!("请输入合法数字!");
                continue;
            }
        };
        attempts += 1;

        match guess.cmp(&secret) {
            std::cmp::Ordering::Less => println!("太小了!"),
            std::cmp::Ordering::Greater => println!("太大了!"),
            std::cmp::Ordering::Equal => {
                let score = 100 - attempts * 10;
                println!("🎉 猜对了! 答案 {secret}, 共猜 {attempts} 次, 总分 {score}");
                assert_eq!(attempts, 3);
                assert_eq!(score, 70);
                finished = true;
            }
        }
    }
    assert!(finished, "必须完成游戏后再退出");
    println!("guessing_full 样例运行通过");
}