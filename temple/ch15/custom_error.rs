//! 样例：自定义错误类型 —— 手动 enum + Display + Error（第 15.5.1 节）
//! 说明：本样例用纯标准库实现 thiserror 的等价语义；
//!       生产中可用 thiserror::derive 替换样板代码（见文档 15.5.2）。

use std::fmt;

#[derive(Debug)]
enum MyError {
    NotFound(String),
    InvalidInput(String),
    Io(std::io::Error),
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MyError::NotFound(p) => write!(f, "找不到: {p}"),
            MyError::InvalidInput(s) => write!(f, "非法输入: {s}"),
            MyError::Io(e) => write!(f, "IO 错误: {e}"),
        }
    }
}

impl std::error::Error for MyError {}

// 让 io::Error 自动转成 MyError::Io（等价 thiserror 的 #[from]）
impl From<std::io::Error> for MyError {
    fn from(e: std::io::Error) -> Self {
        MyError::Io(e)
    }
}

// 有了 Error + From，就能被 ? 传播
fn read_shaped(path: &str) -> Result<String, MyError> {
    let s = std::fs::read_to_string(path).map_err(|e| match e.kind() {
        // 文件不存在 → NotFound（体现"错误分类"价值）
        std::io::ErrorKind::NotFound => MyError::NotFound(path.to_string()),
        _ => MyError::Io(e),
    })?;
    if s.trim().is_empty() {
        return Err(MyError::InvalidInput(String::from("空文件")));
    }
    Ok(s)
}

fn main() {
    let temp = std::env::temp_dir().join("temple_ch15_custom.txt");
    std::fs::write(&temp, "data\n").unwrap();
    assert_eq!(read_shaped(temp.to_str().unwrap()).unwrap(), "data\n");
    std::fs::remove_file(&temp).unwrap();

    // 各错误分支验证
    assert!(matches!(
        read_shaped("C:/这个文件肯定不存在.txt"),
        Err(MyError::NotFound(_))
    ));

    let temp2 = std::env::temp_dir().join("temple_ch15_empty.txt");
    std::fs::write(&temp2, "").unwrap();
    assert!(matches!(
        read_shaped(temp2.to_str().unwrap()),
        Err(MyError::InvalidInput(_))
    ));
    std::fs::remove_file(&temp2).unwrap();

    println!("custom_error 样例运行通过");
}