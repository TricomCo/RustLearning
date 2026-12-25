//! 样例：Option<T> 与 Result<T, E> —— 消灭 null 的两大神器（第 8.4 节）
//! 运行：cargo run -p ch08 --bin option_result

fn find_index(v: &[i32], target: i32) -> Option<usize> {
    for (i, &x) in v.iter().enumerate() {
        if x == target {
            return Some(i);
        }
    }
    None
}

fn main() {
    let arr = [4, 7, 9];

    // Option 用 match 处理
    match find_index(&arr, 7) {
        Some(i) => assert_eq!(i, 1),
        None => unreachable!(),
    }
    assert!(find_index(&arr, 100).is_none());

    // Option 组合子：map / unwrap_or
    let idx = find_index(&arr, 7);
    assert_eq!(idx.map(|i| i * 2), Some(2));
    let not_found = usize::MAX;
    assert_eq!(find_index(&arr, 99).unwrap_or(not_found), not_found);

    // Result: parse() 返回 Result<u32, ParseIntError>
    let good: Result<u32, _> = "42".parse();
    assert!(good.is_ok());
    assert_eq!(good.unwrap(), 42);

    let bad: Result<u32, _> = "abc".parse();
    assert!(bad.is_err());

    // Result 组合子：unwrap_or 提供兜底默认值
    let default_num: u32 = 0;
    assert_eq!(
        ["42", "xx"]
            .map(|s| s.parse::<u32>().unwrap_or(default_num)),
        [42, 0]
    );

    // 没有 null：Option::None 是唯一"空"的表达
    // （故意从函数获取，避免字面量被 clippy 常量折叠）
    fn find_real(v: &[i32]) -> Option<i32> {
        v.first().copied()
    }
    let none: Option<i32> = find_real(&[]);
    let default: i32 = -1;
    let fallback = none.unwrap_or(default); // 空值兜底
    assert_eq!(fallback, -1);

    println!("option_result 样例运行通过");
}