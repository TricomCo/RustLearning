//! 样例：写文件 —— fs::write / OpenOptions 追加 / BufWriter（第 16.2 节）
//! 运行：cargo run -p ch16 --bin write_file

use std::fs;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("temple_ch16_write");
    fs::create_dir_all(&dir)?;

    // 方式1：一次性写入（覆盖）
    let p1 = dir.join("out.txt");
    fs::write(&p1, b"hello\n")?;
    assert_eq!(fs::read_to_string(&p1)?, "hello\n");

    // 方式2：追加
    let mut f = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&p1)?;
    f.write_all(b"world\n")?;
    drop(f);
    assert_eq!(fs::read_to_string(&p1)?, "hello\nworld\n");

    // 方式3：BufWriter 批量写
    let p2 = dir.join("result.txt");
    let file = fs::File::create(&p2)?;
    let mut w = std::io::BufWriter::new(file);
    for i in 1..=3 {
        writeln!(w, "第 {i} 行")?;
    }
    w.flush()?; // 显式 flush
    assert!(fs::read_to_string(&p2)?.contains("第 3 行"));

    fs::remove_dir_all(&dir)?;
    println!("write_file 样例运行通过");
    Ok(())
}