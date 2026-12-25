//! 样例：move 闭包 —— 把数据所有权安全送进线程（第 22.2 节）
//! 运行：cargo run -p ch22 --bin move_closure
//! 说明：闭包借用会超界报错，move 把所有权移交子线程；主线程随后不能再碰已 move 变量。

use std::thread;

fn main() {
    // 用 vec! 是为了直观演示“堆数据被 move 进线程”；纯数值此处本可用数组
    #[allow(clippy::useless_vec)]
    let v = vec![1, 2, 3];

    // 不加 move 会报错：闭包捕获借用，但编译器不能证明 v 活到子线程结束
    // let handle = thread::spawn(|| { println!("{:?}", v); });
    //                                    ^ borrowed value does not live long enough

    // move：所有权移交子线程
    let handle = thread::spawn(move || {
        let sum: i32 = v.iter().sum();
        sum
    });

    // 这里不能再用 v（已被 move 走）—— 数据竞争在编译期被杜绝
    // println!("{:?}", v); // ❌ borrow of moved value

    let sum = handle.join().expect("子线程 panic");
    assert_eq!(sum, 6);
    println!("move_closure 样例运行通过（子线程算出 {sum}）");
}