//! 样例：Result —— match / 组合子 / 三种获值方式（第 15.1-15.2 节）
//! 运行：cargo run -p ch15 --bin result_basics

fn parse_int(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.trim().parse()
}

fn main() {
    // 用法 1：match 显式分支
    let r = match parse_int("42") {
        Ok(n) => n,
        Err(e) => {
            eprintln!("解析失败: {e}");
            0
        }
    };
    assert_eq!(r, 42);

    // 用法 2：组合子 map / map_err / unwrap_or
    let doubled = "21".parse::<i32>().map(|n| n * 2).unwrap_or(0);
    assert_eq!(doubled, 42);
    let fallback = "abc".parse::<i32>().map_err(|_| "非法输入").unwrap_or(-1);
    assert_eq!(fallback, -1);

    // 用法 3：? 运算符（在返回 Result 的函数内）
    fn double_str(s: &str) -> Result<i32, std::num::ParseIntError> {
        let n: i32 = s.parse()?; // Err 直接返回
        Ok(n * 2)
    }
    assert_eq!(double_str("7").unwrap(), 14);
    assert!(double_str("x").is_err());

    println!("result_basics 样例运行通过");
}