//! 样例：8 个必错片段 —— 用"能编译的正确版"镜像每个陷阱（第 5.6 节）
//! 运行：cargo run -p ch05 --bin pitfall8

fn main() {
    // 1. 移动后使用          -> 正确版: 移动后就不要再碰旧变量
    let a = String::from("x");
    let b = a;
    assert_eq!(b, "x");

    // 2. 传参后使用          -> 正确版: clone 一份再传
    let s = String::from("hi");
    takes_string(s.clone());
    assert_eq!(s, "hi"); // ✅ clone 后原值仍在

    // 3. 返回后失效          -> 正确版: 接收返回值继续用
    let v = vec![1];
    let w = v;
    assert_eq!(w, vec![1]);

    // 4. Copy 类型没事
    let x = 42;
    let y = x;
    assert_eq!(x, 42);
    assert_eq!(y, 42);

    // 5. clone 救场
    let s5 = String::from("hi");
    let t5 = s5.clone();
    assert_eq!(s5, "hi");
    assert_eq!(t5, "hi");

    // 6. 元组含 String -> 整个元组移动
    let tuple = (String::from("a"), 1i32);
    let t2 = tuple;
    assert_eq!(t2.1, 1);

    // 7. 表达式求值不再用到旧世界
    let _ = 42;

    // 8. 返回引用 -> 见 return_ref_error 样例
    println!("pitfall8 样例运行通过");
}

fn takes_string(s: String) {
    let _ = s.len();
}