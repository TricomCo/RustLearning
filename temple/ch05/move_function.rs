//! 样例：函数传参与返回的所有权转移（第 5.3.4 节）
//! 运行：cargo run -p ch05 --bin move_function

fn takes_string(s: String) {
    assert_eq!(s, "hello"); // s 持有所有权
} // s 在此 drop

fn gives() -> String {
    String::from("yours")
}

fn takes_and_gives(s: String) -> String {
    s // 所有权再移出去
}

fn main() {
    // gives() 转移给 s1
    let s1 = gives();
    assert_eq!(s1, "yours");

    // takes_string 拿走所有权 -> s2 失效（用后即失）
    let s2 = String::from("hello");
    takes_string(s2);
    // assert_eq!(s2, "hello"); // ❌ use of moved value

    // takes_and_gives: s3 移动进函数又移回
    let s4 = String::from("world");
    let s5 = takes_and_gives(s4);
    assert_eq!(s5, "world");

    // 所有权"转了一圈"后，原绑定已失效，新绑定可用
    // move 一切发生于编译期，无运行时开销
    println!("move_function 样例运行通过");
}