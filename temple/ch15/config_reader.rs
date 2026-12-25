//! 样例：实战 —— 健壮的配置读取器（第 15 章实战任务）
//! 说明：anyhow::Result/<with_context> 的等价语义用 std 实现；
//!       实际工程可在 [dependencies] 加 anyhow = \"1\" 直接使用。

use std::fmt;

type Result<T> = std::result::Result<T, ConfigError>;

#[derive(Debug)]
enum ConfigError {
    Read(String),
    Port(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read(path) => write!(f, "无法读取 {path}"),
            ConfigError::Port(s) => write!(f, "端口格式不正确: {s}"),
        }
    }
}
impl std::error::Error for ConfigError {}

fn parse_port(s: &str) -> Result<u16> {
    s.trim()
        .parse::<u16>()
        .map_err(|_| ConfigError::Port(s.to_string()))
}

fn load_config(path: &str) -> Result<(String, u16)> {
    let raw =
        std::fs::read_to_string(path).map_err(|_| ConfigError::Read(path.to_string()))?;
    let host = raw.lines().next().unwrap_or_default().to_string();
    let port = raw.lines().nth(1).unwrap_or("8080");
    Ok((host, parse_port(port)?))
}

fn main() {
    // 正常路径：写临时配置
    let temp = std::env::temp_dir().join("temple_ch15_cfg.txt");
    std::fs::write(&temp, "192.168.1.1\n3306\n").unwrap();
    let (host, port) = load_config(temp.to_str().unwrap()).unwrap();
    assert_eq!(host, "192.168.1.1");
    assert_eq!(port, 3306);
    std::fs::remove_file(&temp).unwrap();

    // 缺行时端口给默认 8080
    let temp2 = std::env::temp_dir().join("temple_ch15_cfg2.txt");
    std::fs::write(&temp2, "localhost\n").unwrap();
    let (_, port2) = load_config(temp2.to_str().unwrap()).unwrap();
    assert_eq!(port2, 8080);
    std::fs::remove_file(&temp2).unwrap();

    // 端口非法 → 类型化错误
    let temp3 = std::env::temp_dir().join("temple_ch15_cfg3.txt");
    std::fs::write(&temp3, "loc\nabc\n").unwrap();
    assert!(matches!(
        load_config(temp3.to_str().unwrap()),
        Err(ConfigError::Port(_))
    ));
    std::fs::remove_file(&temp3).unwrap();

    // 文件不存在 → 类型化错误
    assert!(matches!(
        load_config("C:/一定不存在.txt"),
        Err(ConfigError::Read(_))
    ));

    println!("config_reader 样例运行通过");
}