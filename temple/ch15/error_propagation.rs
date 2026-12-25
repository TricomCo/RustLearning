//! 样例：? 运算符 —— 最快的错误传播（第 15.2.3 节）
//! 运行：cargo run -p ch15 --bin error_propagation

use std::fs;
use std::io;

// ? 自动用 From 转换错误类型；最简洁的传播就是直接把 Result 返回
fn read_username(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

// 带数据的错误转换风格：在传播前附加变换
fn read_alt(path: &str) -> io::Result<String> {
    fs::read_to_string(path).map(|s| s.trim().to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 用一个肯定存在的文件验证（写临时文件再删）
    let temp = std::env::temp_dir().join("temple_ch15.txt");
    std::fs::write(&temp, "张三\n")?;
    let user = read_username(temp.to_str().unwrap())?;
    assert_eq!(user, "张三\n");
    assert_eq!(read_alt(temp.to_str().unwrap())?, "张三"); // trim 去掉换行
    std::fs::remove_file(&temp)?;

    // Err 路径：不存在的路径返回 Err（不 panic）
    let missing = read_alt("C:/这个文件肯定不存在.txt");
    assert!(missing.is_err());

    println!("error_propagation 样例运行通过");
    Ok(())
}