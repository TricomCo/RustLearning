//! 样例：路径与元信息 —— Path / metadata（第 16.4 节）
//! 运行：cargo run -p ch16 --bin path_meta

use std::path::Path;

fn main() {
    let p = Path::new("a/b/c.rs");
    assert_eq!(p.file_name().map(|n| n.to_string_lossy().into_owned()).as_deref(), Some("c.rs"));
    assert_eq!(p.parent().map(|x| x.display().to_string()).as_deref(), Some("a/b"));
    assert_eq!(p.extension().map(|e| e.to_string_lossy().into_owned()).as_deref(), Some("rs"));

    // 拼接
    let joined = Path::new("data").join("user.json");
    assert!(joined.ends_with("user.json"));
    assert!(joined.display().to_string().contains("data"));

    // 元数据
    let p2 = Path::new("Cargo.toml");
    if let Ok(md) = std::fs::metadata(p2) {
        assert!(md.is_file());
        assert!(md.len() > 0);
        assert!(!md.is_dir());
    }

    println!("path_meta 样例运行通过");
}