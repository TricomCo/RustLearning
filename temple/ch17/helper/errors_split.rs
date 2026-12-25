//! 文件模块（errors.rs 的 bin 适配）：自定义错误 + 容错读取

use std::path::Path;

pub fn read_or_none(path: &str) -> Option<String> {
    let p = Path::new(path);
    if !p.exists() {
        return None;
    }
    std::fs::read_to_string(p).ok()
}