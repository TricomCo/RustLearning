//! 样例：实战 —— 文件词频统计命令行工具（第 16 章实战任务）
//! 运行：cargo run -p ch16 --bin file_wordcount
//! 使用流程：程序先写临时测试文件，再演示解析参数并统计词频。

use std::env;
use std::fs;

fn main() -> std::io::Result<()> {
    // 准备测试文件：模拟命令行传的文件路径
    let tmp = std::env::temp_dir().join("temple_ch16_wc.txt");
    fs::write(&tmp, "the fox the dog fox fox jump\n")?;

    // 模拟 env::args：真实运行时是用户传入路径
    let args: Vec<String> = vec![
        String::from("file_wordcount"),
        tmp.display().to_string(),
    ];
    let _ = env::args().collect::<Vec<_>>();

    if args.len() < 2 {
        eprintln!("用法: {} <文件名>", args[0]);
        std::process::exit(1);
    }

    let content = fs::read_to_string(&args[1])?;
    let mut freq: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    for w in content.split_whitespace() {
        *freq.entry(w).or_insert(0) += 1;
    }
    let mut items: Vec<_> = freq.into_iter().collect();
    items.sort_by_key(|&(_, c)| std::cmp::Reverse(c));

    // 断言核心逻辑
    assert_eq!(items[0], ("fox", 3));
    assert_eq!(items[1], ("the", 2));

    // 输出前 10
    for (w, c) in items.iter().take(10) {
        println!("{w}: {c}");
    }

    fs::remove_file(&tmp)?;
    println!("file_wordcount 样例运行通过");
    Ok(())
}