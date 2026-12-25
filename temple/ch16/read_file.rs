//! 样例：读文件 —— read_to_string / read / BufReader 逐行（第 16.1 节）
//! 运行：cargo run -p ch16 --bin read_file
//! 说明：使用系统临时目录中的样例文件，避免污染项目结构。

use std::fs;
use std::io::{BufRead, BufReader};

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("temple_ch16_read.txt");
    fs::write(&path, "第一行\n第二行\n第三行\n")?;

    // 方式1：一次性读字符串
    let contents = fs::read_to_string(&path)?;
    assert!(contents.starts_with("第一行"));
    assert_eq!(contents.lines().count(), 3);

    // 方式2：一次性读字节
    let data = fs::read(&path)?;
    assert_eq!(data.len(), contents.len());

    // 方式3：BufReader 逐行
    let file = fs::File::open(&path)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();
    for line in reader.lines() {
        lines.push(line?);
    }
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2], "第三行");

    fs::remove_file(&path)?;
    println!("read_file 样例运行通过");
    Ok(())
}