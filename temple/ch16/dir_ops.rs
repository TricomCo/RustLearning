//! 样例：目录操作 —— create_dir_all / read_dir / remove_dir_all（第 16.3 节）
//! 运行：cargo run -p ch16 --bin dir_ops

use std::fs;

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("temple_ch16_dir");
    // 多层创建
    fs::create_dir_all(dir.join("a/b/c"))?;
    assert!(dir.join("a/b/c").is_dir());

    // 放入文件
    fs::write(dir.join("a/f1.txt"), "1")?;
    fs::write(dir.join("a/b/f2.txt"), "2")?;

    // 递归列出
    fn walk(d: &std::path::Path) -> std::io::Result<i32> {
        let mut count = 0;
        for entry in fs::read_dir(d)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                count += walk(&p)?;
            } else {
                count += 1;
                assert!(p.is_file());
            }
        }
        Ok(count)
    }
    let files = walk(&dir)?;
    assert_eq!(files, 2);

    // remove_dir 只能删空目录
    fs::remove_file(dir.join("a/f1.txt"))?;
    fs::remove_file(dir.join("a/b/f2.txt"))?;
    fs::remove_dir(dir.join("a/b/c"))?;
    // remove_dir_all 递归删除
    fs::remove_dir_all(&dir)?;
    assert!(!dir.exists());

    println!("dir_ops 样例运行通过");
    Ok(())
}