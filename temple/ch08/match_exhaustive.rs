//! 样例：match 穷尽匹配、绑定与 if let/while let（第 8.5 节）
//! 运行：cargo run -p ch08 --bin match_exhaustive

#[allow(dead_code)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn describe(d: Direction) -> &'static str {
    match d {
        Direction::Up => "上",
        Direction::Down => "下",
        Direction::Left => "左",
        Direction::Right => "右",
        // 少一个分支 → 编译错误: non-exhaustive patterns
    }
}

fn main() {
    assert_eq!(describe(Direction::Up), "上");
    assert_eq!(describe(Direction::Down), "下");
    assert_eq!(describe(Direction::Left), "左");
    assert_eq!(describe(Direction::Right), "右");

    // 值模式：| 或、..= 范围、_ 通配符
    let x = 5;
    let label = match x {
        1 => "一",
        2 | 3 => "二或三",
        4..=10 => "四到十",
        _ => "其他",
    };
    assert_eq!(label, "四到十");

    let y = 99;
    let label2 = match y {
        1 => "一",
        2 | 3 => "二或三",
        4..=10 => "四到十",
        _ => "其他",
    };
    assert_eq!(label2, "其他");

    // if let：只关心一个分支
    let some = Some(3);
    if let Some(v) = some {
        assert_eq!(v, 3);
    } else {
        unreachable!();
    }

    // while let：配合 Vec::pop 弹出
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    let mut popped = Vec::new();
    while let Some(top) = stack.pop() {
        popped.push(top);
    }
    assert_eq!(popped, vec![2, 1]);

    println!("match_exhaustive 样例运行通过");
}