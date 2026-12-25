//! 样例：携带数据的枚举 + match 绑定（第 8.3/8.5.2 节）
//! 运行：cargo run -p ch08 --bin enum_message

#[derive(Debug)]
enum Message {
    Quit,                       // 无数据
    Move { x: i32, y: i32 },    // 匿名结构体字段
    Write(String),              // 一个 String
    ChangeColor(i32, i32, i32), // 三个整数
}

fn describe(msg: Message) -> String {
    match msg {
        Message::Quit => "退出".to_string(),
        Message::Write(s) => format!("写入内容: {s}"),
        Message::Move { x, y } => format!("移动到 ({x}, {y})"),
        Message::ChangeColor(r, g, b) => format!("变色 ({r},{g},{b})"),
    }
}

fn main() {
    assert_eq!(describe(Message::Quit), "退出");
    assert_eq!(describe(Message::Write("hi".to_string())), "写入内容: hi");
    assert_eq!(describe(Message::Move { x: 1, y: 2 }), "移动到 (1, 2)");
    assert_eq!(describe(Message::ChangeColor(255, 0, 0)), "变色 (255,0,0)");

    // 枚举也能用 if let 只处理一个分支
    let msg = Message::Write("hello".to_string());
    if let Message::Write(s) = msg {
        assert_eq!(s, "hello");
    }

    println!("enum_message 样例运行通过");
}