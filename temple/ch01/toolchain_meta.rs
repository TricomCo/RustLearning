//! 样例：读懂 Cargo 元信息与编译期常量
//! 运行：cargo run -p ch01 --bin toolchain_meta

fn main() {
    // env! 在编译期读取 Cargo 注入的环境变量
    println!("crate 名称   : {}", env!("CARGO_PKG_NAME"));
    println!("crate 版本   : {}", env!("CARGO_PKG_VERSION"));
    println!("crate 作者   : {}", env!("CARGO_PKG_AUTHORS"));

    // option_env! 语义更安全：变量不存在返回 None，而非编译报错
    // 注意：CARGO_PKG_BINARY_NAME 并非标准变量，应改用 CARGO_BIN_NAME
    let bin = option_env!("CARGO_BIN_NAME").unwrap_or("(无)");
    println!("当前二进制  : {bin}");

    // 运行时的当前工作目录
    println!("当前目录     : {:?}", std::env::current_dir().unwrap());

    // 动态断言：环境变量确实读到了 ch01
    assert_eq!(env!("CARGO_PKG_NAME"), "ch01");
    assert!(!bin.is_empty(), "二进制名不应为空");
    println!("toolchain_meta 样例运行通过");
}
