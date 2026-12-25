//! 样例：猜数字基础版 —— read_line / trim / parse（第 4.2 节）
//! 运行：cargo run -p ch04 --bin guessing_game
//! 说明：通过 BufRead 注入输入，不依赖真实键盘，自动可测。

use std::io::{self, BufRead};

fn main() {
    // 模拟用户输入：第一次猜 50（非法重试）, quit 退出
    let fake_input: &[u8] = b"abc\n50\nquit\n";
    let mut reader = io::BufReader::new(fake_input);

    let secret = 42u32; // 固定种子便于断言
    println!("猜一个 1~100 的数字!");
    loop {
        print!("请输入 > ");
        io::Write::flush(&mut io::stdout()).ok();

        let mut guess = String::new();
        if reader.read_line(&mut guess).expect("读取失败") == 0 {
            break; // EOF
        }

        let guess: u32 = match guess.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("请输入合法数字!");
                continue;
            }
        };
        match guess.cmp(&secret) {
            std::cmp::Ordering::Less => println!("太小了"),
            std::cmp::Ordering::Greater => println!("太大了"),
            std::cmp::Ordering::Equal => {
                println!("猜对了! 答案是 {secret}");
                break;
            }
        }
    }
    println!("guessing_game 样例运行通过");
}